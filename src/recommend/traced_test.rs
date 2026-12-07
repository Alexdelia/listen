use std::path::Path;

use serde_json::Value;

use crate::{
	args::RecommendSource,
	declaration::Source,
	recommend::{
		feed::Report,
		labelled::Labelled,
		local::{Local, standing},
		recommendation::{Near, Origin, Recommendation},
		skip::Skip,
		stream::Stream,
		test_support::{
			Ground, NOTHING_RECORDED, canned, failing, plain_arg, recommended, request, tagged,
		},
		traced::{Tracing, traced},
	},
	test_support::Scratch,
	world::test_support::Refusing,
};

fn stream(count: u8) -> Stream {
	Stream::new(vec![canned((1..=count).map(recommended).collect())], false)
}

fn nothing_recorded(limit: usize) -> Tracing<'static> {
	Tracing {
		limit,
		recording: Path::new(NOTHING_RECORDED),
	}
}

fn report() -> Vec<Report> {
	vec![Report::CollaborativeFiltering {
		username: "alexdelia".to_owned(),
	}]
}

fn traced_json(limit: usize, count: u8, local: Option<&Local>) -> Value {
	let arg = plain_arg();
	let mut out = Vec::new();

	traced(
		&mut out,
		request(
			&arg,
			RecommendSource::CollaborativeFiltering,
			Some("alexdelia"),
		),
		&nothing_recorded(limit),
		local,
		report(),
		&mut stream(count),
		&mut Skip::default(),
	)
	.unwrap();

	serde_json::from_slice(&out).unwrap()
}

#[test]
fn the_trace_lists_what_the_stream_gives_up_to_the_limit() {
	let value = traced_json(2, 3, None);

	let mbid: Vec<&str> = value["recommendation"]
		.as_array()
		.unwrap()
		.iter()
		.map(|each| each["mbid"].as_str().unwrap())
		.collect();
	assert_eq!(
		mbid,
		vec![
			"01010101-0101-0101-0101-010101010101",
			"02020202-0202-0202-0202-020202020202"
		]
	);
}

#[test]
fn the_trace_states_the_request_it_answers() {
	let value = traced_json(2, 1, None);

	assert_eq!(value["arg"]["limit"], 2_u64);
	assert_eq!(value["arg"]["source"], "collaborative-filtering");
	assert_eq!(value["arg"]["target"], "alexdelia");
	assert_eq!(value["arg"]["sort"], "popularity");
	assert_eq!(value["arg"]["unlistened"], false);
	assert_eq!(value["arg"]["backtest"], false);
}

#[test]
fn the_trace_carries_the_reports_of_the_feeds_and_the_skip_counts() {
	let value = traced_json(2, 1, None);

	assert_eq!(
		value["feed"][0]["collaborative_filtering"]["username"],
		"alexdelia"
	);
	assert_eq!(value["skip"]["declared"], 0_u64);
	assert_eq!(value["skip"]["declined"], 0_u64);
	assert_eq!(value["skipped"], Value::Array(Vec::new()));
}

#[test]
fn a_trace_without_an_index_says_nothing_of_one() {
	let value = traced_json(2, 1, None);

	assert!(value.get("index").is_none());
}

#[test]
fn a_trace_over_an_index_states_what_it_was_built_from() {
	let ground = Ground::new("traced_index");
	ground.standing_index();
	let local = standing(&ground.place()).unwrap();

	let value = traced_json(2, 1, Some(&local));

	assert_eq!(value["index"]["built"], "2026-08-15");
}

#[test]
fn a_feed_that_fails_stops_the_trace() {
	let arg = plain_arg();

	let error = traced(
		&mut Vec::new(),
		request(&arg, RecommendSource::CollaborativeFiltering, None),
		&nothing_recorded(2),
		None,
		Vec::new(),
		&mut Stream::new(vec![failing()], false),
		&mut Skip::default(),
	)
	.unwrap_err();

	assert_eq!(error.to_string(), "the feed failed");
}

#[test]
fn an_index_that_cannot_credit_the_recommendations_stops_the_trace() {
	let ground = Ground::new("traced_bare");
	ground.bare_index();
	let local = standing(&ground.place()).unwrap();
	let arg = plain_arg();

	let result = traced(
		&mut Vec::new(),
		request(&arg, RecommendSource::CollaborativeFiltering, None),
		&nothing_recorded(2),
		Some(&local),
		Vec::new(),
		&mut stream(1),
		&mut Skip::default(),
	);

	assert!(result.is_err());
}

#[test]
fn a_writer_that_refuses_stops_the_trace() {
	let arg = plain_arg();

	let error = traced(
		&mut Refusing,
		request(&arg, RecommendSource::CollaborativeFiltering, None),
		&nothing_recorded(2),
		None,
		Vec::new(),
		&mut stream(1),
		&mut Skip::default(),
	)
	.unwrap_err();

	assert_eq!(error.to_string(), "refused");
}

#[test]
fn the_trace_labels_the_recordings_it_names_from_the_recording_directory() {
	let scratch = Scratch::new("traced_labelled");
	let near = Source::from_bytes([9; 16]);
	tagged(scratch.path(), near, "Mela!", "Ryokuoushoku");
	let forecast = Recommendation {
		mbid: Source::from_bytes([1; 16]),
		origin: Origin::Forecast {
			expected: 70.0,
			near: vec![Near {
				quality: 3,
				recording: Labelled::new(near, None),
			}],
			position: 0,
			raw: 70.0,
			redundancy: 0.0,
			support: 5,
			worth: 70.0,
		},
	};
	let arg = plain_arg();
	let mut out = Vec::new();

	traced(
		&mut out,
		request(&arg, RecommendSource::Forecast, None),
		&Tracing {
			limit: 1,
			recording: scratch.path(),
		},
		None,
		Vec::new(),
		&mut Stream::new(vec![canned(vec![forecast])], false),
		&mut Skip::default(),
	)
	.unwrap();

	let value: Value = serde_json::from_slice(&out).unwrap();
	assert_eq!(
		value["recommendation"][0]["origin"]["forecast"]["near"][0]["label"],
		"Mela! - Ryokuoushoku"
	);
}

#[test]
fn a_trace_over_recordings_nobody_tagged_labels_nothing() {
	let near = Source::from_bytes([9; 16]);
	let forecast = Recommendation {
		mbid: Source::from_bytes([1; 16]),
		origin: Origin::Forecast {
			expected: 70.0,
			near: vec![Near {
				quality: 3,
				recording: Labelled::new(near, None),
			}],
			position: 0,
			raw: 70.0,
			redundancy: 0.0,
			support: 5,
			worth: 70.0,
		},
	};
	let arg = plain_arg();
	let mut out = Vec::new();

	traced(
		&mut out,
		request(&arg, RecommendSource::Forecast, None),
		&nothing_recorded(1),
		None,
		Vec::new(),
		&mut Stream::new(vec![canned(vec![forecast])], false),
		&mut Skip::default(),
	)
	.unwrap();

	let value: Value = serde_json::from_slice(&out).unwrap();
	let shown = &value["recommendation"][0]["origin"]["forecast"]["near"][0];
	assert_eq!(shown["mbid"], "09090909-0909-0909-0909-090909090909");
	assert_eq!(shown["label"], Value::Null);
}
