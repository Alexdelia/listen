use std::path::PathBuf;

use crate::{
	dump::Incremental,
	own::{
		Fold,
		taken::taken,
		test_support::{AAAA, OWN, dump, listen},
	},
	test_support::{refusing::Refusing, said::said, scratch},
};

const NUMBER: u32 = 2636;
const NO_WINDOW: [(String, String); 0] = [];

fn incremental(name: &str, start: &str, end: &str, dir: PathBuf) -> Incremental {
	Incremental {
		dir,
		name: name.to_owned(),
		number: NUMBER,
		start: start.to_owned(),
		end: end.to_owned(),
	}
}

fn take(reached: &str, incremental: &Incremental) -> (Fold, String) {
	let db = duckdb::Connection::open_in_memory().unwrap();
	let mut err = Vec::new();

	let fold = taken(&db, incremental, OWN, reached, &mut err).unwrap();

	(fold, said(&err))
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

	let (folded, told) = take(
		"2026-08-21 00:00:03.155180+00:00",
		&incremental(
			"listenbrainz-dump-2026-08-22",
			"2026-08-21 00:00:03.155180+00:00",
			"2026-08-22 00:00:02.641933+00:00",
			dir,
		),
	);

	assert_eq!(folded.play.len(), 1);
	assert_eq!(folded.covered, 1_787_306_400);
	assert_eq!(folded.reached, "2026-08-22 00:00:02.641933+00:00");
	assert_eq!(folded.through, NUMBER);
	assert_eq!(window(&folded), NO_WINDOW);
	assert_eq!(told, "");
}

#[test]
fn a_dump_holding_no_listen_at_all_carries_the_count_to_its_end() {
	let dir = scratch::of("own", "listenless");

	let (folded, told) = take(
		"2026-09-22 00:00:03.049829+00:00",
		&incremental(
			"listenbrainz-dump-2673-20260922-000002-incremental",
			"2026-09-22 00:00:03.049829+00:00",
			"2026-09-22 00:00:02.910209+00:00",
			dir,
		),
	);

	assert!(folded.play.is_empty());
	assert_eq!(folded.reached, "2026-09-22 00:00:02.910209+00:00");
	assert_eq!(window(&folded), NO_WINDOW);
	assert_eq!(told, "");
}

#[test]
fn a_dump_reaching_no_further_than_the_count_is_read_through_rather_than_counted_twice() {
	let dir = dump("twice", &[listen(OWN, AAAA, "2026-07-11 10:00:00")]);

	let (folded, told) = take(
		"2026-07-12 00:00:04.001868+00:00",
		&incremental(
			"listenbrainz-dump-2026-07-12",
			"2026-07-11 00:00:02.000000+00:00",
			"2026-07-12 00:00:02.000000+00:00",
			dir,
		),
	);

	assert!(folded.play.is_empty());
	assert_eq!(folded.reached, "2026-07-12 00:00:04.001868+00:00");
	assert_eq!(folded.through, NUMBER);
	assert_eq!(window(&folded), NO_WINDOW);
	assert_eq!(
		told,
		"listenbrainz-dump-2026-07-12 reaches back into what the count already holds, \
		skipped rather than counted twice\n"
	);
}

#[test]
fn a_dump_reaching_back_into_the_count_and_past_it_leaves_its_whole_window_out() {
	let dir = dump("straddle", &[listen(OWN, AAAA, "2026-07-12 10:00:00")]);

	let (folded, told) = take(
		"2026-07-12 00:00:04.001868+00:00",
		&incremental(
			"listenbrainz-dump-2026-07-13",
			"2026-07-12 00:00:02.000000+00:00",
			"2026-07-13 00:00:02.000000+00:00",
			dir,
		),
	);

	assert!(folded.play.is_empty());
	assert_eq!(folded.reached, "2026-07-13 00:00:02.000000+00:00");
	assert_eq!(
		window(&folded),
		[(
			"2026-07-12 00:00:04.001868+00:00".to_owned(),
			"2026-07-13 00:00:02.000000+00:00".to_owned()
		)]
	);
	assert_eq!(
		told,
		"listenbrainz-dump-2026-07-13 reaches back into what the count already holds, \
		skipped rather than counted twice\n\
		2026-07-12 00:00:04.001868+00:00 to 2026-07-13 00:00:02.000000+00:00 \
		stays out of the count with it\n"
	);
}

#[test]
fn a_dump_whose_window_carries_no_timestamp_is_left_out_rather_than_stopping_the_count_dead() {
	let dir = dump("unstamped", &[listen(OWN, AAAA, "2026-08-21 10:00:00")]);

	let (folded, told) = take(
		"2026-08-21 00:00:03.155180+00:00",
		&incremental(
			"listenbrainz-dump-2026-08-22",
			"2026-08-21 00:00:03.155180+00:00",
			"END_TIMESTAMP",
			dir.clone(),
		),
	);

	assert!(folded.play.is_empty());
	assert_eq!(folded.reached, "2026-08-21 00:00:03.155180+00:00");
	assert_eq!(folded.through, NUMBER);
	assert!(told.starts_with("listenbrainz-dump-2026-08-22 carries no timestamp"));

	let (again, _) = take(
		"2026-08-21 00:00:03.155180+00:00",
		&incremental(
			"listenbrainz-dump-2026-08-22",
			"START_TIMESTAMP",
			"2026-08-22 00:00:02.641933+00:00",
			dir,
		),
	);

	assert!(again.play.is_empty());
	assert_eq!(again.reached, "2026-08-21 00:00:03.155180+00:00");
}

#[test]
fn a_window_no_dump_covers_is_written_down_as_a_hole_in_the_count() {
	let dir = dump("holed", &[listen(OWN, AAAA, "2026-07-23 10:00:00")]);

	let (folded, told) = take(
		"2026-07-12 00:00:04.001868+00:00",
		&incremental(
			"listenbrainz-dump-2026-07-24",
			"2026-07-23 00:00:03.690928+00:00",
			"2026-07-24 00:00:02.000000+00:00",
			dir,
		),
	);

	assert_eq!(folded.play.len(), 1);
	assert_eq!(folded.reached, "2026-07-24 00:00:02.000000+00:00");
	assert_eq!(
		window(&folded),
		[(
			"2026-07-12 00:00:04.001868+00:00".to_owned(),
			"2026-07-23 00:00:03.690928+00:00".to_owned()
		)]
	);
	assert_eq!(
		told,
		"nothing published covers 2026-07-12 00:00:04.001868+00:00 \
		to 2026-07-23 00:00:03.690928+00:00, those listens stay out of the count\n"
	);
}

#[test]
fn a_dump_that_cannot_be_read_is_not_counted() {
	let dir = scratch::of("own", "unlisted").join("missing");
	let db = duckdb::Connection::open_in_memory().unwrap();

	let error = taken(
		&db,
		&incremental(
			"listenbrainz-dump-2026-08-22",
			"2026-08-21 00:00:03.155180+00:00",
			"2026-08-22 00:00:02.641933+00:00",
			dir.clone(),
		),
		OWN,
		"2026-08-21 00:00:03.155180+00:00",
		&mut Vec::new(),
	)
	.err()
	.unwrap();

	assert_eq!(error.to_string(), format!("cannot list {}", dir.display()));
}

#[test]
fn a_notice_the_writer_refuses_stops_the_fold_rather_than_being_dropped() {
	let dir = scratch::of("own", "refused");
	let db = duckdb::Connection::open_in_memory().unwrap();
	let fold = |reached: &str, start: &str, end: &str, word: &str| {
		taken(
			&db,
			&incremental("listenbrainz-dump-2026-07-13", start, end, dir.clone()),
			OWN,
			reached,
			&mut Refusing::to_say(word),
		)
		.err()
		.unwrap()
		.to_string()
	};
	let reached = "2026-07-12 00:00:04.001868+00:00";

	assert_eq!(
		fold(reached, "START_TIMESTAMP", reached, "carries no timestamp"),
		"refused to say carries no timestamp"
	);
	assert_eq!(
		fold(
			reached,
			"2026-07-23 00:00:03.690928+00:00",
			"2026-07-24 00:00:02.000000+00:00",
			"nothing published covers"
		),
		"refused to say nothing published covers"
	);
	assert_eq!(
		fold(
			reached,
			"2026-07-12 00:00:02.000000+00:00",
			"2026-07-13 00:00:02.000000+00:00",
			"reaches back"
		),
		"refused to say reaches back"
	);
	assert_eq!(
		fold(
			reached,
			"2026-07-12 00:00:02.000000+00:00",
			"2026-07-13 00:00:02.000000+00:00",
			"stays out of the count"
		),
		"refused to say stays out of the count"
	);
}
