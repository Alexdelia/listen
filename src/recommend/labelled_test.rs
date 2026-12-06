use std::path::Path;

use crate::{
	declaration::Source,
	recommend::{
		labelled::Labelled,
		test_support::{NOTHING_RECORDED, tagged},
	},
	test_support::Scratch,
	world::test_support::RefusingOn,
};

const MBID: [u8; 16] = [7; 16];

fn labelled() -> Labelled {
	Labelled::new(
		Source::from_bytes(MBID),
		Some("Mela! - Ryokuoushoku".to_owned()),
	)
}

#[test]
fn a_writer_refusing_nothing_takes_the_whole_source() {
	serde_json::to_writer(RefusingOn("nothing of the sort"), &labelled()).unwrap();
}

#[test]
fn a_writer_refusing_the_object_stops_the_source() {
	assert!(serde_json::to_writer(RefusingOn("{"), &labelled()).is_err());
}

#[test]
fn a_writer_refusing_the_mbid_stops_the_source() {
	assert!(serde_json::to_writer(RefusingOn("mbid"), &labelled()).is_err());
}

#[test]
fn a_writer_refusing_the_label_stops_the_source() {
	assert!(serde_json::to_writer(RefusingOn("label"), &labelled()).is_err());
}

#[test]
fn a_given_label_is_written_after_the_mbid() {
	assert_eq!(
		serde_json::to_value(labelled()).unwrap(),
		serde_json::json!({
			"mbid": "07070707-0707-0707-0707-070707070707",
			"label": "Mela! - Ryokuoushoku",
		})
	);
}

#[test]
fn a_recording_nobody_tagged_reads_no_label() {
	let read = Labelled::new(Source::from_bytes(MBID), None).read(Path::new(NOTHING_RECORDED));

	assert!(serde_json::to_value(read).unwrap()["label"].is_null());
}

#[test]
fn a_recording_in_the_given_directory_is_labelled_from_its_tag() {
	let scratch = Scratch::new("labelled_read");
	let source = Source::from_bytes(MBID);
	tagged(scratch.path(), source, "Mela!", "Ryokuoushoku");

	let read = Labelled::new(source, None).read(scratch.path());

	assert_eq!(
		serde_json::to_value(read).unwrap()["label"],
		"Mela! - Ryokuoushoku"
	);
}
