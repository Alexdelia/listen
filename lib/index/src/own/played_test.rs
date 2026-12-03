use std::fs;

use crate::{
	own::{
		played::played,
		test_support::{AAAA, BBBB, OTHER, OWN, indexed, known, listen, unpacked},
	},
	test_support::{refusing::Refusing, reply::printed, said::said, scripted::Scripted},
};

const NAME: &str = "Alexdelia";
const STAMP: &str = "2026-07-12 00:00:04.001868+00:00";

#[test]
fn what_the_own_listener_played_in_the_unpacked_dump_is_counted() {
	let scripted = Scripted::new("played_played", Vec::new());
	known(scripted.cache(), NAME, OWN);
	unpacked(
		scripted.cache(),
		STAMP,
		&[
			listen(OWN, AAAA, "2026-07-01 10:00:00"),
			listen(OWN, AAAA, "2026-07-02 10:00:00"),
			listen(OTHER, BBBB, "2026-07-03 10:00:00"),
		],
	);

	let own = played(&scripted.source(), &mut Vec::new(), NAME)
		.unwrap()
		.unwrap();

	assert_eq!(own.dump, STAMP);
	assert_eq!(own.play.len(), 1);
	assert_eq!(own.play[0].mbid.to_string(), AAAA);
	assert_eq!(own.play[0].plays, 2);
	assert_eq!(own.covered, 1_782_986_400);
}

#[test]
fn the_listener_the_index_was_built_for_is_counted_when_the_dump_names_none() {
	let scripted = Scripted::new("played_indexed", vec![printed("")]);
	indexed(scripted.cache());
	unpacked(
		scripted.cache(),
		STAMP,
		&[listen(OWN, AAAA, "2026-07-01 10:00:00")],
	);

	let own = played(&scripted.source(), &mut Vec::new(), NAME).unwrap();

	assert_eq!(own.map(|counted| counted.play.len()), Some(1));
}

#[test]
fn nobody_to_count_for_leaves_nothing_counted() {
	let scripted = Scripted::new("played_nobody", vec![printed("")]);
	unpacked(
		scripted.cache(),
		STAMP,
		&[listen(OWN, AAAA, "2026-07-01 10:00:00")],
	);

	assert!(
		played(&scripted.source(), &mut Vec::new(), NAME)
			.unwrap()
			.is_none()
	);
}

#[test]
fn no_unpacked_dump_leaves_nothing_counted() {
	let scripted = Scripted::new("played_undumped", Vec::new());
	known(scripted.cache(), NAME, OWN);

	assert!(
		played(&scripted.source(), &mut Vec::new(), NAME)
			.unwrap()
			.is_none()
	);
}

#[test]
fn an_unpacked_dump_without_a_timestamp_leaves_nothing_counted_and_says_so() {
	let scripted = Scripted::new("played_unstamped", Vec::new());
	known(scripted.cache(), NAME, OWN);
	unpacked(
		scripted.cache(),
		"LATEST",
		&[listen(OWN, AAAA, "2026-07-01 10:00:00")],
	);
	let mut err = Vec::new();

	let own = played(&scripted.source(), &mut err, NAME).unwrap();

	assert!(own.is_none());
	assert!(said(&err).starts_with("the unpacked dump LATEST carries no readable timestamp"));
}

#[test]
fn a_dump_holding_nothing_of_the_own_listener_leaves_nothing_counted() {
	let scripted = Scripted::new("played_others", Vec::new());
	known(scripted.cache(), NAME, OWN);
	unpacked(
		scripted.cache(),
		STAMP,
		&[listen(OTHER, AAAA, "2026-07-01 10:00:00")],
	);

	assert!(
		played(&scripted.source(), &mut Vec::new(), NAME)
			.unwrap()
			.is_none()
	);
}

#[test]
fn a_listener_cache_that_cannot_be_read_stops_the_count() {
	let scripted = Scripted::new("played_unreadable_listener", Vec::new());
	fs::create_dir_all(scripted.cache().join("listener").join("Alexdelia.json")).unwrap();

	let error = played(&scripted.source(), &mut Vec::new(), NAME).unwrap_err();

	assert!(error.to_string().starts_with("cannot read "), "{error}");
}

#[test]
fn a_dump_directory_that_cannot_be_made_stops_the_count() {
	let scripted = Scripted::new("played_blocked_dump", Vec::new());
	known(scripted.cache(), NAME, OWN);
	fs::write(scripted.cache().join("dump"), "a file").unwrap();

	let error = played(&scripted.source(), &mut Vec::new(), NAME).unwrap_err();

	assert!(error.to_string().starts_with("cannot create "), "{error}");
}

#[test]
fn an_index_directory_that_cannot_be_made_stops_the_count() {
	let scripted = Scripted::new("played_blocked_index", Vec::new());
	known(scripted.cache(), NAME, OWN);
	unpacked(
		scripted.cache(),
		STAMP,
		&[listen(OWN, AAAA, "2026-07-01 10:00:00")],
	);
	fs::write(scripted.cache().join("index"), "a file").unwrap();

	let error = played(&scripted.source(), &mut Vec::new(), NAME).unwrap_err();

	assert!(error.to_string().starts_with("cannot create "), "{error}");
}

#[test]
fn a_dump_that_cannot_be_read_stops_the_count() {
	let scripted = Scripted::new("played_corrupt", Vec::new());
	known(scripted.cache(), NAME, OWN);
	unpacked(
		scripted.cache(),
		STAMP,
		&[listen(OWN, AAAA, "2026-07-01 10:00:00")],
	);
	fs::write(
		scripted
			.cache()
			.join("dump")
			.join("listen")
			.join("0.parquet"),
		"not parquet",
	)
	.unwrap();

	drop(played(&scripted.source(), &mut Vec::new(), NAME).unwrap_err());
}

#[test]
fn an_unstamped_dump_the_writer_refuses_to_report_stops_the_count() {
	let scripted = Scripted::new("played_refused", Vec::new());
	known(scripted.cache(), NAME, OWN);
	unpacked(
		scripted.cache(),
		"LATEST",
		&[listen(OWN, AAAA, "2026-07-01 10:00:00")],
	);

	let error = played(
		&scripted.source(),
		&mut Refusing::to_say("unpacked dump"),
		NAME,
	)
	.unwrap_err();

	assert_eq!(error.to_string(), "refused to say unpacked dump");
}
