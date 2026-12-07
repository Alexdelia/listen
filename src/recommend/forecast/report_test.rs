use console::strip_ansi_codes;
use serde_json::Value;

use crate::{
	declaration::Source,
	recommend::{
		forecast::{
			calibrate::Calibration,
			predict::{Point, Scored},
			report::{Report, of},
		},
		test_support::tagged,
	},
	test_support::Scratch,
	world::test_support::Refusing,
};

fn scored(byte: u8) -> Scored {
	Scored {
		mbid: Source::from_bytes([byte; 16]),
		raw: 40.0,
		recording_id: byte.into(),
		support: 5,
	}
}

fn printed(report: &Report) -> String {
	let mut out = Vec::new();

	report.print(&mut out).unwrap();

	strip_ansi_codes(&String::from_utf8(out).unwrap()).into_owned()
}

fn json(report: &Report) -> Value {
	serde_json::to_value(report).unwrap()
}

fn nothing_passes() -> Report {
	of(
		Calibration::Uncalibrated { rated: 0 },
		&[],
		false,
		&[(45.0, scored(1)), (30.0, scored(2))],
		0,
	)
}

#[test]
fn a_run_where_nothing_passes_names_the_best_candidate_rejected() {
	let report = json(&nothing_passes());

	assert_eq!(report["passing"], 0_u64);
	assert_eq!(report["candidate"], 2_u64);
	assert_eq!(
		report["best_rejected"]["mbid"],
		Source::from_bytes([1; 16]).to_string()
	);
}

#[test]
fn a_run_where_something_passes_rejects_nothing_and_caps_the_pool() {
	let judged = [(70.0, scored(1)), (60.0, scored(2))];
	let report = json(&of(
		Calibration::Uncalibrated { rated: 0 },
		&[],
		false,
		&judged,
		2,
	));

	assert!(report["best_rejected"].is_null());
	assert_eq!(report["pool"], 2_u64);
}

#[test]
fn the_report_lists_every_rated_pick() {
	let point = [Point::default(), Point::default(), Point::default()];

	let report = of(Calibration::Uncalibrated { rated: 3 }, &point, true, &[], 0);

	assert_eq!(json(&report)["rated"].as_array().map(Vec::len), Some(3));
}

#[test]
fn a_run_where_something_passes_prints_how_many_candidates_reach_q1() {
	let judged = [(70.0, scored(1)), (60.0, scored(2)), (40.0, scored(3))];
	let report = of(
		Calibration::Uncalibrated { rated: 0 },
		&[],
		false,
		&judged,
		2,
	);

	assert_eq!(
		printed(&report),
		"forecast 2 of 3 candidates reach q1 (uncalibrated, 0 rated picks)\n"
	);
}

#[test]
fn a_run_where_nothing_passes_prints_the_best_candidate_and_its_expected_rating() {
	assert_eq!(
		printed(&nothing_passes()),
		format!(
			"no candidate reaches q1, best 45 {}\n",
			Source::from_bytes([1; 16])
		)
	);
}

#[test]
fn a_run_with_no_candidate_at_all_says_so() {
	let report = of(Calibration::Uncalibrated { rated: 0 }, &[], false, &[], 0);

	assert_eq!(printed(&report), "no candidate at all\n");
}

#[test]
fn a_writer_that_refuses_fails_the_report() {
	assert!(nothing_passes().print(&mut Refusing).is_err());
}

fn rated_one() -> Report {
	let point = [Point {
		mbid: Source::from_bytes([1; 16]),
		..Point::default()
	}];

	of(
		Calibration::Uncalibrated { rated: 1 },
		&point,
		false,
		&[],
		0,
	)
}

#[test]
fn a_report_built_for_a_walk_holds_no_label() {
	assert_eq!(json(&rated_one())["rated"][0]["label"], Value::Null);
}

#[test]
fn labelling_a_report_reads_the_tag_of_each_rated_pick_from_the_given_directory() {
	let scratch = Scratch::new("forecast_labelled");
	tagged(
		scratch.path(),
		Source::from_bytes([1; 16]),
		"Mela!",
		"Ryokuoushoku",
	);

	let report = rated_one().labelled(scratch.path());

	assert_eq!(json(&report)["rated"][0]["label"], "Mela! - Ryokuoushoku");
}

#[test]
fn a_rated_pick_serializes_its_quality_under_the_key_q() {
	let rated = &json(&rated_one())["rated"][0];

	assert_eq!(rated["q"], 0_u64);
	assert!(rated.get("quality").is_none());
}
