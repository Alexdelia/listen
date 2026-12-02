use std::{fs, path::PathBuf};

use crate::{
	dump::Listen,
	index,
	rebuild::{newer, worth_rebuilding},
};

const BUILT: &str = "2026-07-12 00:00:04.001868+00:00";

fn listen(name: &str) -> Listen {
	Listen {
		dir: PathBuf::new(),
		name: name.to_string(),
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

fn whole(name: &str) -> PathBuf {
	let dir = crate::test_support::scratch::of("ensure", name);
	let into = dir.join(index::layout::USER_LISTEN);
	let _ = fs::create_dir_all(&into);

	for part in [
		index::layout::RECORDING,
		index::layout::RECORDING_ARTIST,
		index::layout::RECORDING_LISTENER,
		index::layout::USER_STAT,
		index::layout::META,
	] {
		let _ = fs::write(dir.join(part), b"built");
	}
	for bucket in 0..index::layout::BUCKET {
		let _ = fs::write(into.join(index::layout::shard(bucket)), b"built");
	}

	dir
}

#[test]
fn an_index_holding_every_part_is_not_rebuilt_from_the_dump_it_was_built_from() {
	let dir = whole("whole");

	assert!(worth_rebuilding(&dir, &listen(BUILT), BUILT).is_none());
	let _ = fs::remove_dir_all(&dir);
}

#[test]
fn an_index_predating_the_listener_count_counts_it_where_it_stands_rather_than_rebuild() {
	let dir = whole("uncounted");
	let _ = fs::remove_file(dir.join(index::layout::RECORDING_LISTENER));

	assert!(worth_rebuilding(&dir, &listen(BUILT), BUILT).is_none());
	let _ = fs::remove_dir_all(&dir);
}

#[test]
fn an_index_predating_the_listener_stat_is_offered_the_dump_it_was_built_from() {
	let dir = whole("unstated");
	let _ = fs::remove_file(dir.join(index::layout::USER_STAT));

	let reason = worth_rebuilding(&dir, &listen(BUILT), BUILT).unwrap_or_default();

	assert!(reason.contains("listener stat"), "{reason}");
	let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_newer_dump_is_offered_to_an_index_holding_every_part() {
	let dir = whole("newer");

	let reason = worth_rebuilding(&dir, &listen("2026-08-16 00:00:03.000000+00:00"), BUILT)
		.unwrap_or_default();

	assert!(reason.contains(BUILT), "{reason}");
	let _ = fs::remove_dir_all(&dir);
}
