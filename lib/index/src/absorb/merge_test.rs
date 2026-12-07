use std::{fs, io::Write};

use listen_clock::Clock;

use crate::{
	absorb::{
		held::Held,
		merge::merge,
		reach::taken,
		recording,
		test_support::{
			BUILT, DECLARED, FRESH, INDEX_BUILT_ON, LATER, NEXT, OTHER_RECORDING, Opened, POOLED,
			Refusing, Tripwire, board, built, day, fixed, folded, following, incremental, morrow,
			one, plays, said,
		},
		work::{self, Merge},
	},
	index::{
		self,
		layout::{RECORDING, RECORDING_ARTIST, RECORDING_LISTENER, USER_LISTEN, USER_STAT},
	},
	test_support::locked::Locked,
};

fn merged(
	folded: &Opened,
	clock: &dyn Clock,
	keep: bool,
	err: &mut dyn Write,
) -> miette::Result<()> {
	merge(
		&folded.db,
		&board(clock),
		&folded.held(),
		folded.reach.clone(),
		clock,
		keep,
		err,
	)
}

fn staged(folded: &Opened) -> Merge {
	work::merging(&folded.index, &folded.work, &folded.reach.covered).unwrap()
}

fn failure_blocked_by_a_directory_at(part: &str) {
	let folded = folded(&format!("blocked_{part}"));
	let staged = staged(&folded);
	fs::create_dir_all(staged.into.join(part)).unwrap();

	let failure = merged(&folded, &fixed(), false, &mut Vec::new()).unwrap_err();

	assert_eq!(
		failure.to_string(),
		format!("cannot move into {}", staged.into.join(part).display())
	);
	assert_eq!(index::meta::read(&folded.index).unwrap().absorbed, 0);
	fs::remove_dir_all(&folded.dir).unwrap();
}

fn failure_blocked_by_a_file_at(part: &str) {
	let folded = folded(&format!("blocked_{part}"));
	let staged = staged(&folded);
	fs::write(staged.into.join(part), b"in the way").unwrap();

	let failure = merged(&folded, &fixed(), false, &mut Vec::new()).unwrap_err();

	assert_eq!(
		failure.to_string(),
		format!("cannot create {}", staged.into.join(part).display())
	);
	assert_eq!(index::meta::read(&folded.index).unwrap().absorbed, 0);
	fs::remove_dir_all(&folded.dir).unwrap();
}

#[test]
fn a_merge_left_half_done_is_redone_over_a_dump_folded_after_it() {
	let (dir, index, meta) = built("resumed");
	let work = work::open(&index, meta.covered()).unwrap();
	let db = index::session::of(&work).unwrap();
	let mut reach = work::reach(&work, &meta);
	let clock = fixed();
	let board = board(&clock);

	taken(
		&db,
		&work,
		&mut reach,
		&incremental(&dir, BUILT, &day()),
		false,
		&mut Vec::new(),
	)
	.unwrap();
	let staged = work::merging(&index, &work, &reach.covered).unwrap();
	drop(recording::of(&db, &board, &staged, false, &mut Vec::new()).unwrap());

	taken(
		&db,
		&work,
		&mut reach,
		&following(&dir, &morrow()),
		false,
		&mut Vec::new(),
	)
	.unwrap();
	merge(
		&db,
		&board,
		&Held {
			index: &index,
			meta: &meta,
			work: &work,
		},
		reach,
		&clock,
		false,
		&mut Vec::new(),
	)
	.unwrap();

	assert_eq!(
		one::<i64>(&index, "select count(*)::bigint from recording"),
		i64::try_from(DECLARED + OTHER_RECORDING + 2).unwrap(),
		"the dump folded after the merge died reaches the index too"
	);
	assert_eq!(plays(&index, POOLED, FRESH + 1), 3);
	assert_eq!(plays(&index, POOLED, FRESH), 3);
	assert_eq!(index::meta::read(&index).unwrap().covered(), LATER);
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_merge_dates_the_index_it_publishes_by_the_clock_it_is_given() {
	let folded = folded("dated");

	merged(&folded, &fixed(), false, &mut Vec::new()).unwrap();

	assert_eq!(
		index::meta::read(&folded.index).unwrap().built,
		INDEX_BUILT_ON
	);
	fs::remove_dir_all(&folded.dir).unwrap();
}

#[test]
fn a_merge_says_what_it_merges_and_how_far_the_index_reaches() {
	let folded = folded("said");
	let mut out = Vec::new();

	merged(&folded, &fixed(), false, &mut out).unwrap();

	assert_eq!(
		said(&out),
		format!("\nmerging 1 absorbed dump into the index\n\nindex absorbed up to {NEXT}\n")
	);
	fs::remove_dir_all(&folded.dir).unwrap();
}

#[test]
fn a_merge_removes_its_work_directory_unless_asked_to_keep_it() {
	let folded = folded("released");

	merged(&folded, &fixed(), false, &mut Vec::new()).unwrap();

	assert!(!folded.work.exists());
	fs::remove_dir_all(&folded.dir).unwrap();
}

#[test]
fn a_merge_asked_to_keep_its_work_directory_leaves_it_and_says_so() {
	let folded = folded("kept");
	let mut out = Vec::new();

	merged(&folded, &fixed(), true, &mut out).unwrap();

	assert!(folded.work.exists());
	assert_eq!(
		said(&out),
		format!(
			"\nmerging 1 absorbed dump into the index\n\n\
			DECLARATIVE_LISTEN_KEEP is set, keeping {work}\n\
			index absorbed up to {NEXT}\n",
			work = folded.work.display()
		)
	);
	fs::remove_dir_all(&folded.dir).unwrap();
}

#[test]
fn a_merge_that_cannot_announce_itself_stages_nothing() {
	let folded = folded("mute");

	let failure = merged(&folded, &fixed(), false, &mut Refusing::to_say("merging")).unwrap_err();

	assert_eq!(failure.to_string(), "refused to say merging");
	assert!(!folded.work.join("merge").exists());
	fs::remove_dir_all(&folded.dir).unwrap();
}

#[test]
fn a_merge_whose_staging_directory_cannot_be_made_names_it() {
	let folded = folded("unstageable");
	let locked = Locked::new(&folded.work);

	let failure = merged(&folded, &fixed(), false, &mut Vec::new()).unwrap_err();

	assert_eq!(
		failure.to_string(),
		format!("cannot create {}", folded.work.join("merge").display())
	);
	drop(locked);
	fs::remove_dir_all(&folded.dir).unwrap();
}

#[test]
fn a_merge_whose_recording_part_cannot_be_staged_fails() {
	failure_blocked_by_a_directory_at(RECORDING);
}

#[test]
fn a_merge_whose_credit_part_cannot_be_staged_fails() {
	failure_blocked_by_a_directory_at(RECORDING_ARTIST);
}

#[test]
fn a_merge_whose_listen_part_cannot_be_staged_fails() {
	failure_blocked_by_a_file_at(USER_LISTEN);
}

#[test]
fn a_merge_whose_listener_part_cannot_be_staged_fails() {
	failure_blocked_by_a_directory_at(RECORDING_LISTENER);
}

#[test]
fn a_merge_whose_stat_part_cannot_be_staged_fails() {
	failure_blocked_by_a_file_at(work::STAT);
}

#[test]
fn a_merge_whose_user_stat_part_cannot_be_staged_fails() {
	failure_blocked_by_a_directory_at(USER_STAT);
}

#[test]
fn a_merge_whose_recording_vanishes_before_it_is_counted_publishes_nothing() {
	let folded = folded("vanished");
	let vanishing = staged(&folded).into.join(RECORDING);
	let clock = Tripwire::over(vanishing.clone());

	let failure = merged(&folded, &clock, false, &mut Vec::new()).unwrap_err();

	assert_eq!(
		failure.to_string().lines().next(),
		Some(
			format!(
				"IO Error: No files found that match the pattern \"{}\"",
				vanishing.display()
			)
			.as_str()
		)
	);
	assert_eq!(index::meta::read(&folded.index).unwrap().absorbed, 0);
	fs::remove_dir_all(&folded.dir).unwrap();
}

#[test]
fn a_merge_whose_index_cannot_be_replaced_names_what_it_could_not_remove() {
	let folded = folded("unpublishable");
	let locked = Locked::new(&folded.index);

	let failure = merged(&folded, &fixed(), false, &mut Vec::new()).unwrap_err();

	assert_eq!(
		failure.to_string(),
		format!("cannot remove {}", folded.index.join("meta.json").display())
	);
	drop(locked);
	fs::remove_dir_all(&folded.dir).unwrap();
}

#[test]
fn a_merge_that_cannot_say_where_it_kept_its_work_fails() {
	let folded = folded("unsayable");
	let mut out = Refusing::to_say(folded.work.display().to_string());

	let failure = merged(&folded, &fixed(), true, &mut out).unwrap_err();

	assert_eq!(
		failure.to_string(),
		format!("refused to say {}", folded.work.display())
	);
	fs::remove_dir_all(&folded.dir).unwrap();
}

#[test]
fn a_merge_that_cannot_announce_the_keep_says_the_work_was_kept_instead() {
	let folded = folded("keep_fallback");
	let mut out = Refusing::to_say("is set, keeping");

	merged(&folded, &fixed(), true, &mut out).unwrap();

	assert_eq!(
		said(out.accepted()),
		format!(
			"\nmerging 1 absorbed dump into the index\n\nwork directory kept at {work}\nindex absorbed up to {NEXT}\n",
			work = folded.work.display()
		)
	);
	assert!(folded.work.exists());
	fs::remove_dir_all(&folded.dir).unwrap();
}

#[test]
fn a_merge_that_cannot_say_how_far_the_index_reaches_fails_after_publishing() {
	let folded = folded("unsaid");

	let failure = merged(
		&folded,
		&fixed(),
		false,
		&mut Refusing::to_say("index absorbed up to"),
	)
	.unwrap_err();

	assert_eq!(failure.to_string(), "refused to say index absorbed up to");
	assert_eq!(index::meta::read(&folded.index).unwrap().covered(), NEXT);
	fs::remove_dir_all(&folded.dir).unwrap();
}
