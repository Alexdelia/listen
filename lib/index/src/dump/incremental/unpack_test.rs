use std::fs;

use indicatif::ProgressBar;

use crate::test_support::{locked::Locked, scratch};

use super::{
	pending::Pending,
	test_support::{archive_of, archived, pending},
	unpack::{stem, unpack},
};

const STEM: &str = "2636-20260822-000002";
const FILE_LIST: [(&str, &str); 2] = [("SCHEMA_SEQUENCE", "1\n"), ("START_TIMESTAMP", "start\n")];

fn bar() -> ProgressBar {
	ProgressBar::hidden()
}

fn same_name_as_its_directory() -> Pending {
	Pending {
		archive: "incremental.tar".to_owned(),
		..pending(STEM, 1)
	}
}

#[test]
fn an_archive_is_unpacked_into_the_directory_every_dump_is_moved_to() {
	let root = scratch::of("unpack", "whole");
	let waiting = pending(STEM, 1);
	archived(&root, &waiting.archive, stem(&waiting.archive), &FILE_LIST);
	let bar = bar();
	bar.set_length(1 << 20);

	let dir = unpack(&root, &waiting, &bar).unwrap();

	assert_eq!(dir, root.join("incremental"));
	assert_eq!(
		fs::read_to_string(dir.join("SCHEMA_SEQUENCE")).unwrap(),
		"1\n"
	);
	assert!(!root.join(stem(&archive_of(STEM))).exists());
	assert!(bar.position() > 0);
}

#[test]
fn a_dump_unpacked_before_is_replaced_by_the_new_one() {
	let root = scratch::of("unpack", "replaced");
	fs::create_dir_all(root.join("incremental")).unwrap();
	fs::write(root.join("incremental").join("stale"), "").unwrap();
	let waiting = pending(STEM, 1);
	archived(&root, &waiting.archive, stem(&waiting.archive), &FILE_LIST);

	let dir = unpack(&root, &waiting, &bar()).unwrap();

	assert!(!dir.join("stale").exists());
	assert!(dir.join("START_TIMESTAMP").exists());
}

#[test]
fn an_archive_that_is_not_there_cannot_be_opened() {
	let root = scratch::of("unpack", "absent");

	let error = unpack(&root, &pending(STEM, 1), &bar()).unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot open {}", root.join(archive_of(STEM)).display())
	);
}

#[test]
fn an_archive_that_is_no_tar_cannot_be_unpacked() {
	let root = scratch::of("unpack", "garbage");
	fs::write(root.join(archive_of(STEM)), [b'x'; 1024]).unwrap();

	let error = unpack(&root, &pending(STEM, 1), &bar()).unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot unpack {}", root.join(archive_of(STEM)).display())
	);
}

#[test]
fn an_archive_holding_no_dump_directory_is_refused() {
	let root = scratch::of("unpack", "shapeless");
	archived(&root, &archive_of(STEM), "something_else", &FILE_LIST);

	let error = unpack(&root, &pending(STEM, 1), &bar()).unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("{} held no dump directory", archive_of(STEM))
	);
}

#[test]
fn a_dump_unpacked_before_that_cannot_be_removed_is_reported() {
	let root = scratch::of("unpack", "stuck");
	let stuck = root.join("incremental").join("stuck");
	fs::create_dir_all(&stuck).unwrap();
	fs::write(stuck.join("file"), "").unwrap();
	let waiting = pending(STEM, 1);
	archived(&root, &waiting.archive, stem(&waiting.archive), &FILE_LIST);
	let locked = Locked::new(&stuck);

	let error = unpack(&root, &waiting, &bar()).unwrap_err();

	drop(locked);
	assert_eq!(
		error.to_string(),
		format!("cannot remove {}", root.join("incremental").display())
	);
}

#[test]
fn a_dump_that_cannot_be_moved_into_place_is_reported() {
	let root = scratch::of("unpack", "unmovable");
	let waiting = same_name_as_its_directory();
	archived(&root, &waiting.archive, "incremental", &FILE_LIST);

	let error = unpack(&root, &waiting, &bar()).unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot move into {}", root.join("incremental").display())
	);
}

#[test]
fn the_directory_inside_an_archive_is_named_after_it() {
	assert_eq!(
		stem("listenbrainz-spark-dump-2636-20260822-000002-incremental.tar"),
		"listenbrainz-spark-dump-2636-20260822-000002-incremental"
	);
}
