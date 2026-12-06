use std::fs;

use crate::{
	args::RecommendSort,
	meta_brainz::test_support::permissive,
	recommend::{
		feed::Report,
		listen_count::Report as ListenCountReport,
		skip::Skip,
		stream::Stream,
		test_support::{Ground, canned, failing, recommended},
		walk::walk,
	},
	world::test_support::{Refusing, in_memory},
};

fn header() -> Report {
	Report::ListenCount(ListenCountReport {
		artist: "Pendulum".to_owned(),
		dated: 1,
		ranked: 2,
		recording: 3,
		sort: RecommendSort::Popularity,
	})
}

#[test]
fn every_report_is_printed_before_the_walk_starts() {
	let ground = Ground::new("walk_reports");
	let (mut world, heard) = in_memory();

	walk(
		&mut world,
		&ground.place(),
		&permissive(),
		vec![header(), header()],
		&mut Stream::new(Vec::new(), false),
		&mut Skip::default(),
		false,
	)
	.unwrap();

	assert_eq!(
		console::strip_ansi_codes(&heard.out.text()),
		"Pendulum 2 listened of 3 recording\nPendulum 2 listened of 3 recording\n"
	);
}

#[test]
fn a_report_that_cannot_be_printed_stops_the_walk_before_it_starts() {
	let ground = Ground::new("walk_unprintable");
	let (mut world, _heard) = in_memory();
	world.out = Box::new(Refusing);

	let error = walk(
		&mut world,
		&ground.place(),
		&permissive(),
		vec![header()],
		&mut Stream::new(vec![failing()], false),
		&mut Skip::default(),
		false,
	)
	.unwrap_err();

	assert_eq!(error.to_string(), "refused");
}

#[test]
fn a_recommendation_the_out_refuses_stops_the_walk_before_it_is_matched() {
	let ground = Ground::new("walk_unshown");
	let (mut world, heard) = in_memory();
	world.out = Box::new(Refusing);

	let error = walk(
		&mut world,
		&ground.place(),
		&permissive(),
		Vec::new(),
		&mut Stream::new(vec![canned(vec![recommended(1)])], false),
		&mut Skip::default(),
		false,
	)
	.unwrap_err();

	assert_eq!(error.to_string(), "refused");
	assert_eq!(heard.err.text(), "");
}

#[test]
fn a_stream_that_fails_stops_the_walk_with_its_error() {
	let ground = Ground::new("walk_failing_stream");
	let (mut world, _heard) = in_memory();

	let error = walk(
		&mut world,
		&ground.place(),
		&permissive(),
		Vec::new(),
		&mut Stream::new(vec![failing()], false),
		&mut Skip::default(),
		false,
	)
	.unwrap_err();

	assert_eq!(error.to_string(), "the feed failed");
}

#[test]
fn a_recommendation_that_cannot_be_matched_falls_back_to_the_declare_prompt() {
	let ground = Ground::new("walk_unmatched");
	let (mut world, heard) = in_memory();

	let error = walk(
		&mut world,
		&ground.place(),
		&permissive(),
		Vec::new(),
		&mut Stream::new(vec![canned(vec![recommended(1)])], false),
		&mut Skip::default(),
		false,
	)
	.unwrap_err();

	assert!(heard.err.text().contains("failed to fetch recording "));
	assert_eq!(error.to_string(), "cannot read stdin");
	assert_eq!(fs::read_to_string(ground.declaration()).unwrap(), "[]");
}
