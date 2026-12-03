use std::{fs, path::PathBuf};

use crate::{
	build::test_support::{DUMP, declaration, whole},
	decide::Refuse,
	dump::Listen,
	index,
	rebuild::{asked, newer, rebuilt, worth_rebuilding},
	test_support::{
		accept::Accept,
		clock::{INDEX_BUILT_ON, fixed},
		refusing::Refusing,
		said::said,
		scratch,
	},
};

const BUILT: &str = "2026-07-12 00:00:04.001868+00:00";

fn listen(name: &str) -> Listen {
	Listen {
		dir: PathBuf::new(),
		name: name.to_owned(),
	}
}

#[test]
fn the_dump_an_index_was_built_from_is_never_one_to_rebuild_from() {
	assert!(!newer(&listen(BUILT), BUILT));
}

#[test]
fn a_dump_reaching_past_the_index_baseline_is_one_to_rebuild_from() {
	assert!(newer(&listen("2026-08-16 00:00:03.000000+00:00"), BUILT));
}

#[test]
fn a_dump_older_than_the_index_baseline_is_left_where_it_lies() {
	assert!(!newer(&listen("2026-06-01 00:00:03.000000+00:00"), BUILT));
}

#[test]
fn a_dump_whose_name_says_nothing_is_still_offered() {
	assert!(newer(&listen("listen"), BUILT));
}

fn whole_index(name: &str) -> PathBuf {
	let dir = scratch::of("ensure", name);
	let into = dir.join(index::layout::USER_LISTEN);
	fs::create_dir_all(&into).unwrap();

	for part in [
		index::layout::RECORDING,
		index::layout::RECORDING_ARTIST,
		index::layout::RECORDING_LISTENER,
		index::layout::USER_STAT,
		index::layout::META,
	] {
		fs::write(dir.join(part), b"built").unwrap();
	}
	for bucket in 0..index::layout::BUCKET {
		fs::write(into.join(index::layout::shard(bucket)), b"built").unwrap();
	}

	dir
}

#[test]
fn an_index_holding_every_part_is_not_rebuilt_from_the_dump_it_was_built_from() {
	let dir = whole_index("whole");

	assert!(worth_rebuilding(&dir, &listen(BUILT), BUILT).is_none());
}

#[test]
fn an_index_predating_the_listener_count_counts_it_where_it_stands_rather_than_rebuild() {
	let dir = whole_index("uncounted");
	fs::remove_file(dir.join(index::layout::RECORDING_LISTENER)).unwrap();

	assert!(worth_rebuilding(&dir, &listen(BUILT), BUILT).is_none());
}

#[test]
fn an_index_predating_the_listener_stat_is_offered_the_dump_it_was_built_from() {
	let dir = whole_index("unstated");
	fs::remove_file(dir.join(index::layout::USER_STAT)).unwrap();

	let reason = worth_rebuilding(&dir, &listen(BUILT), BUILT).unwrap_or_default();

	assert!(reason.contains("listener stat"), "{reason}");
}

#[test]
fn a_newer_dump_is_offered_to_an_index_holding_every_part() {
	let dir = whole_index("newer");

	let reason = worth_rebuilding(&dir, &listen("2026-08-16 00:00:03.000000+00:00"), BUILT)
		.unwrap_or_default();

	assert!(reason.contains(BUILT), "{reason}");
}

#[test]
fn the_dump_and_the_reason_to_rebuild_from_it_are_said_before_asking() {
	let mut out = Vec::new();

	assert!(asked(&listen(BUILT), "newer than the index", &Accept, &mut out).unwrap());

	assert_eq!(
		said(&out),
		format!(
			"\nlisten dump {BUILT} unpacked, newer than the index, rebuilding replaces the index, \
			resets what it absorbed and may be long\n"
		)
	);
}

#[test]
fn what_the_person_answers_is_what_is_asked() {
	assert!(asked(&listen(BUILT), "why", &Accept, &mut Vec::new()).unwrap());
	assert!(!asked(&listen(BUILT), "why", &Refuse, &mut Vec::new()).unwrap());
}

#[test]
fn a_writer_refusing_the_reason_stops_the_question_from_being_asked() {
	let failure = asked(
		&listen(BUILT),
		"why",
		&Accept,
		&mut Refusing::to_say("listen dump"),
	)
	.unwrap_err();

	assert_eq!(failure.to_string(), "refused to say listen dump");
}

#[test]
fn a_rebuilt_index_is_dated_by_the_clock_and_its_dump_is_released() {
	let dir = scratch::of("rebuild", "released");
	let index = dir.join("index");
	fs::create_dir_all(&index).unwrap();
	let dump = whole(&dir);
	let mut out = Vec::new();

	rebuilt(
		&index,
		&dump,
		&declaration(),
		None,
		&fixed(),
		false,
		&mut out,
	)
	.unwrap();

	let meta = index::meta::read(&index).unwrap();
	assert_eq!(meta.built, INDEX_BUILT_ON);
	assert_eq!(meta.dump, DUMP);
	assert!(!dump.dir.exists());
	let said = said(&out);
	assert!(said.contains("index built\n"), "{said}");
	assert!(said.contains("index built, releasing its "), "{said}");
}

#[test]
fn a_rebuilt_index_keeps_its_dump_when_asked_to() {
	let dir = scratch::of("rebuild", "kept");
	let index = dir.join("index");
	fs::create_dir_all(&index).unwrap();
	let dump = whole(&dir);
	let mut out = Vec::new();

	rebuilt(
		&index,
		&dump,
		&declaration(),
		None,
		&fixed(),
		true,
		&mut out,
	)
	.unwrap();

	assert!(dump.dir.is_dir());
	assert!(
		said(&out).contains(&format!(
			"DECLARATIVE_LISTEN_KEEP is set, keeping {}\n",
			dump.dir.display()
		)),
		"{}",
		said(&out)
	);
}

#[test]
fn a_dump_that_cannot_be_built_is_left_where_it_lies() {
	let dir = scratch::of("rebuild", "unbuilt");
	let index = dir.join("index");
	fs::create_dir_all(&index).unwrap();
	let dump = whole(&dir);
	fs::remove_file(dump.dir.join("0.parquet")).unwrap();
	let mut out = Vec::new();

	let failure = rebuilt(
		&index,
		&dump,
		&declaration(),
		None,
		&fixed(),
		false,
		&mut out,
	)
	.unwrap_err();

	assert!(
		failure.to_string().contains("no parquet shard"),
		"{failure}"
	);
	assert!(dump.dir.is_dir());
	assert!(!said(&out).contains("releasing"));
}
