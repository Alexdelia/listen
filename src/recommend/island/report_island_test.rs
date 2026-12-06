use serde_json::Value;

use crate::{
	declaration::Source,
	recommend::{
		island::{
			report_island::Island,
			test_support::{cohort, island, library},
		},
		test_support::tagged,
	},
	test_support::Scratch,
};

#[test]
fn an_island_reports_what_it_found_and_what_it_holds() {
	let library = library(&[&[0, 1, 2][..]; 4], 5);

	let report = Island::of(&island("pair", &[1, 3]), &cohort(4), &[], &library);

	assert_eq!(report.name, "pair");
	assert_eq!(report.candidate, 0);
	assert_eq!(report.cohort.size, 4);
	assert_eq!(report.seed.len(), 2);
	assert_eq!(report.seed[0].listener, 3);
	assert_eq!(report.seed[0].quality, 3);
	assert!((report.quality - 3.0).abs() < f32::EPSILON);
}

#[test]
fn a_member_missing_from_the_library_is_left_out_of_the_seeds() {
	let library = library(&[&[0][..]], 1);

	let report = Island::of(&island("lost", &[0, 7]), &cohort(1), &[], &library);

	assert_eq!(report.seed.len(), 1);
}

#[test]
fn an_island_serialises_its_quality_as_q() {
	let library = library(&[&[0][..]], 1);

	let report = Island::of(&island("one", &[0]), &cohort(1), &[], &library);
	let json = serde_json::to_value(report).unwrap();

	assert!(json.get("q").is_some());
	assert!(json["seed"][0].get("q").is_some());
	assert!(json.get("quality").is_none());
}

#[test]
fn an_island_built_for_a_walk_holds_no_label() {
	let library = library(&[&[0, 1, 2][..]; 4], 5);

	let report = Island::of(&island("pair", &[1, 3]), &cohort(4), &[], &library);

	let value = serde_json::to_value(report).unwrap();
	assert_eq!(value["seed"][0]["label"], Value::Null);
	assert_eq!(value["seed"][1]["label"], Value::Null);
}

#[test]
fn labelling_an_island_reads_the_tag_of_each_seed_from_the_given_directory() {
	let scratch = Scratch::new("island_labelled");
	tagged(
		scratch.path(),
		Source::from_bytes([1; 16]),
		"Mela!",
		"Ryokuoushoku",
	);
	let library = library(&[&[0, 1, 2][..]; 4], 5);

	let report =
		Island::of(&island("pair", &[1, 3]), &cohort(4), &[], &library).labelled(scratch.path());

	let value = serde_json::to_value(report).unwrap();
	assert_eq!(value["seed"][0]["label"], "Mela! - Ryokuoushoku");
	assert_eq!(value["seed"][1]["label"], Value::Null);
}
