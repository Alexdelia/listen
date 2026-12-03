use std::fs;

use crate::{
	absorb::{
		reach::taken,
		test_support::{
			AFTER_A_HOLE, BEFORE_THE_INDEX, BUILT, NEXT, POOLED, Refusing, absorb, built, day,
			incremental, listenless, opened, plays, said,
		},
		work,
	},
	index,
};

#[test]
fn a_dump_reaching_back_into_the_index_is_never_counted_twice() {
	let (dir, index, meta) = built("overlap");
	let held = plays(&index, POOLED, 0);

	let reach = absorb(&index, &meta, &incremental(&dir, BEFORE_THE_INDEX, &day())).unwrap();

	assert_eq!(plays(&index, POOLED, 0), held);
	assert_eq!(reach.absorbed, 0);
	assert_eq!(reach.gap.len(), 1);
	assert_eq!(reach.covered, NEXT);
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_dump_holding_no_listen_folds_nothing_and_carries_the_index_to_its_end() {
	let (dir, index, meta) = built("listenless");
	let held = plays(&index, POOLED, 0);

	let reach = absorb(&index, &meta, &listenless(&dir)).unwrap();

	assert_eq!(plays(&index, POOLED, 0), held);
	assert_eq!(reach.covered, NEXT);
	assert!(reach.gap.is_empty());
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_dump_skipped_as_already_held_is_still_one_the_index_read_through() {
	let (dir, index, meta) = built("skipped_through");

	let reach = absorb(&index, &meta, &incremental(&dir, BEFORE_THE_INDEX, &day())).unwrap();

	assert_eq!(reach.absorbed, 0);
	assert_eq!(reach.through, Some(2594));
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_index_records_the_number_of_the_last_dump_it_absorbed() {
	let (dir, index, meta) = built("through");

	drop(absorb(&index, &meta, &incremental(&dir, BUILT, &day())).unwrap());

	assert_eq!(index::meta::read(&index).unwrap().through, Some(2594));
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn absorbing_the_same_dump_again_never_counts_it_twice() {
	let (dir, index, meta) = built("idempotent");

	drop(absorb(&index, &meta, &incremental(&dir, BUILT, &day())).unwrap());
	let absorbed = index::meta::read(&index).unwrap();
	let once = plays(&index, POOLED, 0);

	let work = work::open(&index, absorbed.covered()).unwrap();
	let db = index::session::of(&work).unwrap();
	let mut reach = work::reach(&work, &absorbed);
	let again = incremental(&dir, BUILT, &day());

	taken(&db, &work, &mut reach, &again, false, &mut Vec::new()).unwrap();

	assert_eq!(
		reach.absorbed, 0,
		"a dump the index already reached is skipped"
	);
	assert_eq!(
		reach.covered,
		absorbed.covered(),
		"what the index reaches never moves backwards"
	);
	assert!(
		reach.gap.is_empty(),
		"a dump holding no window of its own leaves no hole to repair"
	);
	assert_eq!(plays(&index, POOLED, 0), once);
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_dump_leaving_a_hole_says_which_window_nobody_published() {
	let mut opened = opened("hole");
	let mut out = Vec::new();

	taken(
		&opened.db,
		&opened.work,
		&mut opened.reach,
		&incremental(&opened.dir, AFTER_A_HOLE, &day()),
		false,
		&mut out,
	)
	.unwrap();

	assert_eq!(
		said(&out),
		format!(
			"nothing published covers {BUILT} to {AFTER_A_HOLE}, those listens are out of reach\n"
		)
	);
	fs::remove_dir_all(&opened.dir).unwrap();
}

#[test]
fn a_dump_reaching_back_says_it_is_skipped_and_names_the_window_it_leaves() {
	let mut opened = opened("skipped_said");
	let skipped = incremental(&opened.dir, BEFORE_THE_INDEX, &day());
	let mut out = Vec::new();

	taken(
		&opened.db,
		&opened.work,
		&mut opened.reach,
		&skipped,
		false,
		&mut out,
	)
	.unwrap();

	assert_eq!(
		said(&out),
		format!(
			"{name} reaches back into what the index already holds, skipped rather than counted twice\n\
			nothing published covers {BUILT} to {NEXT}, those listens are out of reach\n",
			name = skipped.name
		)
	);
	fs::remove_dir_all(&opened.dir).unwrap();
}

#[test]
fn a_dump_that_adjoins_the_index_says_nothing() {
	let mut opened = opened("adjoining");
	let mut out = Vec::new();

	taken(
		&opened.db,
		&opened.work,
		&mut opened.reach,
		&incremental(&opened.dir, BUILT, &day()),
		false,
		&mut out,
	)
	.unwrap();

	assert_eq!(said(&out), "");
	fs::remove_dir_all(&opened.dir).unwrap();
}

#[test]
fn an_index_reaching_a_timestamp_nobody_can_read_folds_nothing() {
	let mut opened = opened("unreadable_covered");
	opened.reach.covered = "sometime".to_owned();

	let failure = taken(
		&opened.db,
		&opened.work,
		&mut opened.reach,
		&incremental(&opened.dir, BUILT, &day()),
		false,
		&mut Vec::new(),
	)
	.unwrap_err();

	assert_eq!(failure.to_string(), "cannot read the timestamp sometime");
	fs::remove_dir_all(&opened.dir).unwrap();
}

#[test]
fn a_dump_starting_at_a_timestamp_nobody_can_read_folds_nothing() {
	let mut opened = opened("unreadable_start");

	let failure = taken(
		&opened.db,
		&opened.work,
		&mut opened.reach,
		&incremental(&opened.dir, "whenever", &day()),
		false,
		&mut Vec::new(),
	)
	.unwrap_err();

	assert_eq!(failure.to_string(), "cannot read the timestamp whenever");
	fs::remove_dir_all(&opened.dir).unwrap();
}

#[test]
fn a_dump_reaching_back_and_ending_at_a_timestamp_nobody_can_read_stops_after_saying_so() {
	let mut opened = opened("unreadable_end");
	let mut skipped = incremental(&opened.dir, BEFORE_THE_INDEX, &day());
	skipped.end = "eventually".to_owned();
	let mut out = Vec::new();

	let failure = taken(
		&opened.db,
		&opened.work,
		&mut opened.reach,
		&skipped,
		false,
		&mut out,
	)
	.unwrap_err();

	assert_eq!(failure.to_string(), "cannot read the timestamp eventually");
	assert!(said(&out).contains("skipped rather than counted twice"));
	fs::remove_dir_all(&opened.dir).unwrap();
}

#[test]
fn a_hole_that_cannot_be_said_stops_the_fold() {
	let mut opened = opened("hole_unsaid");

	let failure = taken(
		&opened.db,
		&opened.work,
		&mut opened.reach,
		&incremental(&opened.dir, AFTER_A_HOLE, &day()),
		false,
		&mut Refusing::to_say("nothing published covers"),
	)
	.unwrap_err();

	assert_eq!(
		failure.to_string(),
		"refused to say nothing published covers"
	);
	assert!(opened.reach.gap.is_empty());
	fs::remove_dir_all(&opened.dir).unwrap();
}

#[test]
fn a_skip_that_cannot_be_said_stops_the_fold() {
	let mut opened = opened("skip_unsaid");

	let failure = taken(
		&opened.db,
		&opened.work,
		&mut opened.reach,
		&incremental(&opened.dir, BEFORE_THE_INDEX, &day()),
		false,
		&mut Refusing::to_say("reaches back"),
	)
	.unwrap_err();

	assert_eq!(failure.to_string(), "refused to say reaches back");
	assert!(opened.reach.gap.is_empty());
	fs::remove_dir_all(&opened.dir).unwrap();
}

#[test]
fn a_hole_left_by_a_skip_that_cannot_be_said_stops_the_fold() {
	let mut opened = opened("skip_hole_unsaid");

	let failure = taken(
		&opened.db,
		&opened.work,
		&mut opened.reach,
		&incremental(&opened.dir, BEFORE_THE_INDEX, &day()),
		false,
		&mut Refusing::to_say("nothing published covers"),
	)
	.unwrap_err();

	assert_eq!(
		failure.to_string(),
		"refused to say nothing published covers"
	);
	assert!(opened.reach.gap.is_empty());
	fs::remove_dir_all(&opened.dir).unwrap();
}
