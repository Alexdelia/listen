use std::{fs, path::PathBuf};

use crate::{
	dump::Incremental,
	own::{
		Fold,
		fold::taken,
		test_support::{AAAA, OWN, dump, listen},
	},
};

fn incremental(name: &str, start: &str, end: &str, dir: PathBuf) -> Incremental {
	Incremental {
		dir,
		name: name.to_string(),
		number: NUMBER,
		start: start.to_string(),
		end: end.to_string(),
	}
}

const NUMBER: u32 = 2636;
const NO_WINDOW: [(String, String); 0] = [];

fn take(reached: &str, incremental: &Incremental) -> Fold {
	let db = duckdb::Connection::open_in_memory().unwrap_or_else(|_| unreachable!());

	taken(&db, incremental, OWN, reached).unwrap_or_else(|e| unreachable!("{e}"))
}

fn window(fold: &Fold) -> Vec<(String, String)> {
	fold.gap
		.iter()
		.map(|gap| (gap.from.clone(), gap.to.clone()))
		.collect()
}

#[test]
fn a_dump_starting_where_the_count_stopped_adds_what_it_holds_of_ours() {
	let dir = dump("folded", &[listen(OWN, AAAA, "2026-08-21 10:00:00")]);

	let taken = take(
		"2026-08-21 00:00:03.155180+00:00",
		&incremental(
			"listenbrainz-dump-2026-08-22",
			"2026-08-21 00:00:03.155180+00:00",
			"2026-08-22 00:00:02.641933+00:00",
			dir.clone(),
		),
	);

	assert_eq!(taken.play.len(), 1);
	assert_eq!(taken.reached, "2026-08-22 00:00:02.641933+00:00");
	assert_eq!(taken.through, NUMBER);
	assert_eq!(window(&taken), NO_WINDOW);
	let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_dump_holding_no_listen_at_all_carries_the_count_to_its_end() {
	let dir = crate::test_support::scratch::of("own", "listenless");

	let taken = take(
		"2026-09-22 00:00:03.049829+00:00",
		&incremental(
			"listenbrainz-dump-2673-20260922-000002-incremental",
			"2026-09-22 00:00:03.049829+00:00",
			"2026-09-22 00:00:02.910209+00:00",
			dir.clone(),
		),
	);

	assert!(taken.play.is_empty());
	assert_eq!(taken.reached, "2026-09-22 00:00:02.910209+00:00");
	assert_eq!(window(&taken), NO_WINDOW);
	let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_dump_reaching_no_further_than_the_count_is_read_through_rather_than_counted_twice() {
	let dir = dump("twice", &[listen(OWN, AAAA, "2026-07-11 10:00:00")]);

	let taken = take(
		"2026-07-12 00:00:04.001868+00:00",
		&incremental(
			"listenbrainz-dump-2026-07-12",
			"2026-07-11 00:00:02.000000+00:00",
			"2026-07-12 00:00:02.000000+00:00",
			dir.clone(),
		),
	);

	assert!(taken.play.is_empty());
	assert_eq!(taken.reached, "2026-07-12 00:00:04.001868+00:00");
	assert_eq!(taken.through, NUMBER);
	assert_eq!(window(&taken), NO_WINDOW);
	let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_dump_reaching_back_into_the_count_and_past_it_leaves_its_whole_window_out() {
	let dir = dump("straddle", &[listen(OWN, AAAA, "2026-07-12 10:00:00")]);

	let taken = take(
		"2026-07-12 00:00:04.001868+00:00",
		&incremental(
			"listenbrainz-dump-2026-07-13",
			"2026-07-12 00:00:02.000000+00:00",
			"2026-07-13 00:00:02.000000+00:00",
			dir.clone(),
		),
	);

	assert!(taken.play.is_empty());
	assert_eq!(taken.reached, "2026-07-13 00:00:02.000000+00:00");
	assert_eq!(
		window(&taken),
		[(
			"2026-07-12 00:00:04.001868+00:00".to_string(),
			"2026-07-13 00:00:02.000000+00:00".to_string()
		)]
	);
	let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_dump_whose_window_carries_no_timestamp_is_left_out_rather_than_stopping_the_count_dead() {
	let dir = dump("unstamped", &[listen(OWN, AAAA, "2026-08-21 10:00:00")]);

	let taken = take(
		"2026-08-21 00:00:03.155180+00:00",
		&incremental(
			"listenbrainz-dump-2026-08-22",
			"2026-08-21 00:00:03.155180+00:00",
			"END_TIMESTAMP",
			dir.clone(),
		),
	);

	assert!(taken.play.is_empty());
	assert_eq!(taken.reached, "2026-08-21 00:00:03.155180+00:00");
	assert_eq!(taken.through, NUMBER);

	let taken = take(
		"2026-08-21 00:00:03.155180+00:00",
		&incremental(
			"listenbrainz-dump-2026-08-22",
			"START_TIMESTAMP",
			"2026-08-22 00:00:02.641933+00:00",
			dir.clone(),
		),
	);

	assert!(taken.play.is_empty());
	assert_eq!(taken.reached, "2026-08-21 00:00:03.155180+00:00");
	let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_window_no_dump_covers_is_written_down_as_a_hole_in_the_count() {
	let dir = dump("holed", &[listen(OWN, AAAA, "2026-07-23 10:00:00")]);

	let taken = take(
		"2026-07-12 00:00:04.001868+00:00",
		&incremental(
			"listenbrainz-dump-2026-07-24",
			"2026-07-23 00:00:03.690928+00:00",
			"2026-07-24 00:00:02.000000+00:00",
			dir.clone(),
		),
	);

	assert_eq!(taken.play.len(), 1);
	assert_eq!(taken.reached, "2026-07-24 00:00:02.000000+00:00");
	assert_eq!(
		window(&taken),
		[(
			"2026-07-12 00:00:04.001868+00:00".to_string(),
			"2026-07-23 00:00:03.690928+00:00".to_string()
		)]
	);
	let _ = fs::remove_dir_all(&dir);
}
