use std::{path::Path, sync::Arc, time::SystemTime};

use chrono::NaiveDate;
use console::strip_ansi_codes;
use listen_clock::test_support::Manual;

use crate::{
	args::RecommendSort,
	recommend::{
		feed::Report,
		forecast, island,
		listen_count::Report as ListenCountReport,
		local::standing,
		log::Log,
		test_support::{Ground, NOTHING_RECORDED, plain_arg},
	},
	world::test_support::{Refusing, mute},
};

fn printed(report: Report) -> String {
	let mut out = Vec::new();
	report.print(&mut out).unwrap();

	strip_ansi_codes(&String::from_utf8(out).unwrap()).into_owned()
}

#[test]
fn a_remote_report_serializes_under_its_source_name() {
	let value = serde_json::to_value(Report::CollaborativeFiltering {
		username: "alexdelia".to_owned(),
	})
	.unwrap_or_default();

	assert_eq!(value["collaborative_filtering"]["username"], "alexdelia");
}

#[test]
fn a_collaborative_filtering_report_prints_nothing() {
	let report = Report::CollaborativeFiltering {
		username: "alexdelia".to_owned(),
	};

	assert_eq!(printed(report), "");
}

#[test]
fn a_weekly_exploration_report_prints_nothing() {
	let report = Report::WeeklyExploration {
		username: "alexdelia".to_owned(),
		week: vec![NaiveDate::from_ymd_opt(2026, 7, 13).unwrap()],
	};

	assert_eq!(printed(report), "");
}

#[test]
fn a_listen_count_report_prints_its_header() {
	let report = Report::ListenCount(ListenCountReport {
		artist: "Pendulum".to_owned(),
		dated: 1,
		ranked: 2,
		recording: 3,
		sort: RecommendSort::Popularity,
	});

	assert_eq!(printed(report), "Pendulum 2 listened of 3 recording\n");
}

#[test]
fn an_island_report_prints_what_the_island_feed_found() {
	let ground = Ground::new("feed_island_report");
	ground.standing_index();
	let local = standing(&ground.place()).unwrap();
	let fed = island::feed(
		&local,
		&plain_arg(),
		Log::off(),
		Arc::new(Manual::at(SystemTime::UNIX_EPOCH)),
		mute(),
		ground.place().recording,
	)
	.unwrap();

	let text = printed(fed.report);

	assert_eq!(
		text,
		"index 2026-08-15: 0 recording 0 listen 0 user\n\nno island has a candidate\n"
	);
}

#[test]
fn a_forecast_report_prints_its_summary() {
	let ground = Ground::new("feed_forecast_report");
	ground.standing_index();
	let local = standing(&ground.place()).unwrap();
	let fed = forecast::feed(
		&local,
		&plain_arg(),
		Log::off(),
		&ground.scratch().join("island.jsonl"),
		ground.cache(),
		Arc::new(Manual::at(SystemTime::UNIX_EPOCH)),
	)
	.unwrap();

	let text = printed(fed.report);

	assert_eq!(text, "no candidate at all\n");
}

#[test]
fn a_report_that_cannot_be_written_fails_with_the_writer() {
	let report = Report::ListenCount(ListenCountReport {
		artist: "Pendulum".to_owned(),
		dated: 1,
		ranked: 2,
		recording: 3,
		sort: RecommendSort::Popularity,
	});

	let error = report.print(&mut Refusing).unwrap_err();

	assert_eq!(error.to_string(), "refused");
}

fn kept_by_labelling(report: Report) {
	let before = serde_json::to_value(&report).unwrap();

	let after = serde_json::to_value(report.labelled(Path::new(NOTHING_RECORDED))).unwrap();

	assert_eq!(after, before);
}

#[test]
fn labelling_keeps_a_remote_report_as_it_was() {
	kept_by_labelling(Report::CollaborativeFiltering {
		username: "alexdelia".to_owned(),
	});
	kept_by_labelling(Report::WeeklyExploration {
		username: "alexdelia".to_owned(),
		week: vec![NaiveDate::from_ymd_opt(2026, 7, 13).unwrap()],
	});
	kept_by_labelling(Report::ListenCount(ListenCountReport {
		artist: "Pendulum".to_owned(),
		dated: 1,
		ranked: 2,
		recording: 3,
		sort: RecommendSort::Popularity,
	}));
}

#[test]
fn labelling_keeps_an_index_report_as_it_was() {
	let ground = Ground::new("feed_labelled");
	ground.standing_index();
	let local = standing(&ground.place()).unwrap();
	let clock = || Arc::new(Manual::at(SystemTime::UNIX_EPOCH));

	let island = island::feed(
		&local,
		&plain_arg(),
		Log::off(),
		clock(),
		mute(),
		ground.place().recording,
	)
	.unwrap();
	let forecast = forecast::feed(
		&local,
		&plain_arg(),
		Log::off(),
		&ground.scratch().join("island.jsonl"),
		ground.cache(),
		clock(),
	)
	.unwrap();

	kept_by_labelling(island.report);
	kept_by_labelling(forecast.report);
}
