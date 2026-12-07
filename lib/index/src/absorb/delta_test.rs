use std::fs;

use crate::{
	absorb::{
		delta::fold,
		test_support::{BUILT, built, day, incremental, listenless},
		work::{self, ARTIST, LIBRARY},
	},
	index,
	test_support::locked::Locked,
};

#[test]
fn a_dump_folds_into_the_plays_and_the_credits_it_holds() {
	let (dir, index, meta) = built("fold");
	let work = work::open(&index, meta.covered()).unwrap();
	let db = index::session::of(&work).unwrap();

	fold(
		&db,
		&work,
		&incremental(&dir, BUILT, &day()),
		false,
		&mut Vec::new(),
	)
	.unwrap();

	assert!(work::folded(&work, LIBRARY));
	assert!(work::folded(&work, ARTIST));
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_dump_holding_no_listen_folds_nothing() {
	let (dir, index, meta) = built("fold_nothing");
	let work = work::open(&index, meta.covered()).unwrap();
	let db = index::session::of(&work).unwrap();

	fold(&db, &work, &listenless(&dir), false, &mut Vec::new()).unwrap();

	assert!(!work::folded(&work, LIBRARY));
	assert!(!work::folded(&work, ARTIST));
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_dump_already_folded_is_never_read_again() {
	let (dir, index, meta) = built("fold_twice");
	let work = work::open(&index, meta.covered()).unwrap();
	let db = index::session::of(&work).unwrap();
	let again = incremental(&dir, BUILT, &day());
	fold(&db, &work, &again, false, &mut Vec::new()).unwrap();

	fs::write(again.dir.join("0.parquet"), b"torn after the first fold").unwrap();

	fold(&db, &work, &again, false, &mut Vec::new()).unwrap();
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_dump_that_cannot_be_listed_is_named_in_the_error() {
	let (dir, index, meta) = built("fold_unlisted");
	let work = work::open(&index, meta.covered()).unwrap();
	let db = index::session::of(&work).unwrap();
	let gone = incremental(&dir, BUILT, &day());
	fs::remove_dir_all(&gone.dir).unwrap();

	let failure = fold(&db, &work, &gone, false, &mut Vec::new()).unwrap_err();

	assert_eq!(
		failure.to_string(),
		format!("cannot list {}", gone.dir.display())
	);
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_work_directory_that_cannot_take_the_fold_is_named_in_the_error() {
	let (dir, index, meta) = built("fold_unwritable");
	let work = work::open(&index, meta.covered()).unwrap();
	let db = index::session::of(&work).unwrap();
	let locked = Locked::new(&work);

	let failure = fold(
		&db,
		&work,
		&incremental(&dir, BUILT, &day()),
		false,
		&mut Vec::new(),
	)
	.unwrap_err();

	assert_eq!(
		failure.to_string(),
		format!("cannot create {}", work::delta(&work, LIBRARY).display())
	);
	drop(locked);
	fs::remove_dir_all(&dir).unwrap();
}
