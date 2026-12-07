use std::fs;

use crate::{
	absorb::work::{Reach, delta, folded, merging, open, reach, reached},
	index::{Gap, Meta, layout::RECORDING},
	test_support::{locked::Locked, scratch},
	work::LIBRARY,
};

const BUILT: &str = "2026-07-12 00:00:04.001868+00:00";

fn meta(covered: Option<&str>) -> Meta {
	Meta {
		built: "2026-08-15".to_owned(),
		dump: BUILT.to_owned(),
		own: Some(1),
		reached: covered.map(str::to_owned),
		through: None,
		gap: Vec::new(),
		absorbed: 0,
		user: 5,
		recording: 35,
		user_listen: 200,
	}
}

#[test]
fn a_fresh_run_starts_where_the_index_left_off() {
	let dir = scratch::of("absorb_work", "fresh");
	let work = open(&dir, BUILT).unwrap();

	assert_eq!(reach(&work, &meta(None)).covered, BUILT);
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_index_coverage_wins_over_the_dump_it_was_built_from() {
	let dir = scratch::of("absorb_work", "reached");
	let work = open(&dir, "2026-08-01 00:00:03.000000+00:00").unwrap();

	assert_eq!(
		reach(&work, &meta(Some("2026-08-01 00:00:03.000000+00:00"))).covered,
		"2026-08-01 00:00:03.000000+00:00"
	);
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_run_that_died_resumes_where_its_last_fold_reached() {
	let dir = scratch::of("absorb_work", "resume");
	let work = open(&dir, BUILT).unwrap();

	reached(
		&work,
		&Reach {
			absorbed: 18,
			covered: "2026-08-10 00:00:02.000000+00:00".to_owned(),
			gap: vec![Gap {
				from: BUILT.to_owned(),
				to: "2026-07-23 00:00:03.690928+00:00".to_owned(),
			}],
			through: Some(2620),
		},
		false,
		&mut Vec::new(),
	)
	.unwrap();

	let again = open(&dir, BUILT).unwrap();
	let resumed = reach(&again, &meta(None));

	assert_eq!(resumed.covered, "2026-08-10 00:00:02.000000+00:00");
	assert_eq!(resumed.absorbed, 18);
	assert_eq!(resumed.through, Some(2620));
	assert_eq!(resumed.gap.len(), 1);
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_reach_that_cannot_be_written_names_the_file_it_was_written_to() {
	let dir = scratch::of("absorb_work", "unwritable");
	let work = open(&dir, BUILT).unwrap();
	let partial = work.join("reach.writing");
	fs::create_dir_all(&partial).unwrap();

	let failure = reached(&work, &reaching_nothing(), false, &mut Vec::new()).unwrap_err();

	assert_eq!(
		failure.to_string(),
		format!("cannot write {}", partial.display())
	);
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_republished_index_throws_away_what_was_folded_against_the_old_one() {
	let dir = scratch::of("absorb_work", "stale");
	let work = open(&dir, BUILT).unwrap();
	fs::create_dir_all(delta(&work, LIBRARY)).unwrap();
	fs::write(delta(&work, LIBRARY).join("0.parquet"), b"folded").unwrap();

	let again = open(&dir, "2026-08-22 00:00:02.641933+00:00").unwrap();

	assert!(!folded(&again, LIBRARY));
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_dump_folded_after_a_merge_staged_a_part_throws_that_part_away() {
	let dir = scratch::of("absorb_work", "folded_after");
	let work = open(&dir, BUILT).unwrap();
	let merge = merging(&dir, &work, "2026-08-10 00:00:02.000000+00:00").unwrap();
	let staged = merge.into.join(RECORDING);
	fs::write(&staged, b"merged").unwrap();

	let again = merging(&dir, &work, "2026-08-11 00:00:02.000000+00:00").unwrap();

	assert_eq!(again.into, merge.into);
	assert!(!staged.exists());
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_merge_retried_over_the_same_fold_keeps_what_it_staged() {
	let dir = scratch::of("absorb_work", "retried");
	let work = open(&dir, BUILT).unwrap();
	let covered = "2026-08-10 00:00:02.000000+00:00";
	let merge = merging(&dir, &work, covered).unwrap();
	let staged = merge.into.join(RECORDING);
	fs::write(&staged, b"merged").unwrap();

	drop(merging(&dir, &work, covered).unwrap());

	assert!(staged.exists());
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_merge_that_cannot_make_its_staging_directory_names_it() {
	let dir = scratch::of("absorb_work", "unstageable");
	let work = open(&dir, BUILT).unwrap();
	let locked = Locked::new(&work);

	let failure = merging(&dir, &work, BUILT).err().unwrap();

	assert_eq!(
		failure.to_string(),
		format!("cannot create {}", work.join("merge").display())
	);
	drop(locked);
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn nothing_folded_is_nothing_to_merge() {
	let dir = scratch::of("absorb_work", "empty");
	let work = open(&dir, BUILT).unwrap();

	assert!(!folded(&work, LIBRARY));

	fs::create_dir_all(delta(&work, LIBRARY)).unwrap();
	fs::write(delta(&work, LIBRARY).join("0.parquet"), b"folded").unwrap();

	assert!(folded(&work, LIBRARY));
	fs::remove_dir_all(&dir).unwrap();
}

fn reaching_nothing() -> Reach {
	Reach {
		absorbed: 0,
		covered: BUILT.to_owned(),
		gap: Vec::new(),
		through: None,
	}
}
