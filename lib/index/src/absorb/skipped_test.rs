use std::fs;

use crate::{
	absorb::{
		reach::taken,
		skipped::skipped,
		test_support::{
			BEFORE_THE_INDEX, NEXT, Refusing, built, day, incremental, listenless, opened, said,
		},
		work::{self, LIBRARY},
	},
	index,
};

#[test]
fn a_chain_that_folded_nothing_still_records_the_window_it_skipped() {
	let (dir, index, meta) = built("skipped");
	let work = work::open(&index, meta.covered()).unwrap();
	let db = index::session::of(&work).unwrap();
	let mut reach = work::reach(&work, &meta);

	taken(
		&db,
		&work,
		&mut reach,
		&incremental(&dir, BEFORE_THE_INDEX, &day()),
		false,
		&mut Vec::new(),
	)
	.unwrap();

	assert!(!work::folded(&work, LIBRARY));
	skipped(&index, &meta, &reach, &mut Vec::new()).unwrap();

	let now = index::meta::read(&index).unwrap();

	assert_eq!(now.covered(), NEXT);
	assert_eq!(now.gap.len(), 1);
	assert_eq!(now.absorbed, 0);
	assert_eq!(
		now.recording, meta.recording,
		"the parts it published nothing over never moved"
	);
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_chain_of_listenless_dumps_still_carries_the_index_through_them() {
	let (dir, index, meta) = built("listenless_chain");
	let work = work::open(&index, meta.covered()).unwrap();
	let db = index::session::of(&work).unwrap();
	let mut reach = work::reach(&work, &meta);

	taken(
		&db,
		&work,
		&mut reach,
		&listenless(&dir),
		false,
		&mut Vec::new(),
	)
	.unwrap();

	assert!(!work::folded(&work, LIBRARY));
	skipped(&index, &meta, &reach, &mut Vec::new()).unwrap();

	let now = index::meta::read(&index).unwrap();

	assert_eq!(now.covered(), NEXT);
	assert_eq!(now.through, Some(2594));
	assert!(now.gap.is_empty());
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_chain_that_skipped_nothing_leaves_the_index_as_it_stands() {
	let opened = opened("quiet");

	skipped(&opened.index, &opened.meta, &opened.reach, &mut Vec::new()).unwrap();

	assert!(index::meta::read(&opened.index).unwrap().reached.is_none());
	fs::remove_dir_all(&opened.dir).unwrap();
}

#[test]
fn a_chain_that_skipped_nothing_says_only_that_nothing_was_absorbed() {
	let opened = opened("quiet_said");
	let mut out = Vec::new();

	skipped(&opened.index, &opened.meta, &opened.reach, &mut out).unwrap();

	assert_eq!(said(&out), "nothing absorbed\n");
	fs::remove_dir_all(&opened.dir).unwrap();
}

#[test]
fn a_chain_that_skipped_a_window_says_it_is_recorded_on_the_index() {
	let mut opened = opened("window_said");
	taken(
		&opened.db,
		&opened.work,
		&mut opened.reach,
		&incremental(&opened.dir, BEFORE_THE_INDEX, &day()),
		false,
		&mut Vec::new(),
	)
	.unwrap();
	let mut out = Vec::new();

	skipped(&opened.index, &opened.meta, &opened.reach, &mut out).unwrap();

	assert_eq!(
		said(&out),
		"nothing absorbed\nthe window those dumps left uncovered is recorded on the index\n"
	);
	fs::remove_dir_all(&opened.dir).unwrap();
}

#[test]
fn a_chain_of_listenless_dumps_records_its_reach_without_naming_a_window() {
	let mut opened = opened("listenless_said");
	taken(
		&opened.db,
		&opened.work,
		&mut opened.reach,
		&listenless(&opened.dir),
		false,
		&mut Vec::new(),
	)
	.unwrap();
	let mut out = Vec::new();

	skipped(&opened.index, &opened.meta, &opened.reach, &mut out).unwrap();

	assert_eq!(said(&out), "nothing absorbed\n");
	fs::remove_dir_all(&opened.dir).unwrap();
}

#[test]
fn a_chain_that_cannot_say_nothing_was_absorbed_fails_before_recording_anything() {
	let mut opened = opened("unsaid_nothing");
	taken(
		&opened.db,
		&opened.work,
		&mut opened.reach,
		&listenless(&opened.dir),
		false,
		&mut Vec::new(),
	)
	.unwrap();

	let failure = skipped(
		&opened.index,
		&opened.meta,
		&opened.reach,
		&mut Refusing::to_say("nothing absorbed"),
	)
	.unwrap_err();

	assert_eq!(failure.to_string(), "refused to say nothing absorbed");
	assert_eq!(
		index::meta::read(&opened.index).unwrap().covered(),
		opened.meta.covered()
	);
	fs::remove_dir_all(&opened.dir).unwrap();
}

#[test]
fn a_chain_that_cannot_say_which_window_it_recorded_fails_after_recording_it() {
	let mut opened = opened("unsaid_window");
	taken(
		&opened.db,
		&opened.work,
		&mut opened.reach,
		&incremental(&opened.dir, BEFORE_THE_INDEX, &day()),
		false,
		&mut Vec::new(),
	)
	.unwrap();

	let failure = skipped(
		&opened.index,
		&opened.meta,
		&opened.reach,
		&mut Refusing::to_say("uncovered"),
	)
	.unwrap_err();

	assert_eq!(failure.to_string(), "refused to say uncovered");
	assert_eq!(index::meta::read(&opened.index).unwrap().covered(), NEXT);
	fs::remove_dir_all(&opened.dir).unwrap();
}

#[test]
fn an_index_that_cannot_record_what_the_chain_reached_is_named_in_the_error() {
	let mut opened = opened("unwritable");
	taken(
		&opened.db,
		&opened.work,
		&mut opened.reach,
		&listenless(&opened.dir),
		false,
		&mut Vec::new(),
	)
	.unwrap();
	let gone = opened.dir.join("gone");

	let failure = skipped(&gone, &opened.meta, &opened.reach, &mut Vec::new()).unwrap_err();

	assert_eq!(
		failure.to_string(),
		format!("cannot write {}", gone.join("meta.json").display())
	);
	fs::remove_dir_all(&opened.dir).unwrap();
}
