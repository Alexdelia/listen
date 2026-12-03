use std::{fs, os::unix::fs::symlink, path::Path};

use indicatif::ProgressBar;

use crate::{
	dump::incremental::test_support::archived,
	test_support::{locked::Locked, scratch},
};

use super::{find::STAMP, unpack::unpack, unpacked::LISTEN};

const TAR: &str = "listens.tar";

fn stamped(stamp: &str) -> [(&str, &str); 2] {
	[(STAMP, stamp), ("0.parquet", "")]
}

fn bar() -> ProgressBar {
	ProgressBar::hidden()
}

fn stamp_of(dir: &Path) -> String {
	fs::read_to_string(dir.join(STAMP)).unwrap()
}

#[test]
fn an_archive_is_unpacked_into_the_directory_every_dump_is_moved_to() {
	let root = scratch::of("unpack", "whole");
	archived(&root, TAR, "dump-a", &stamped("20260712-000004\n"));
	let bar = bar();
	bar.set_length(1 << 20);

	let dir = unpack(&root.join(TAR), &root, &bar).unwrap();

	assert_eq!(dir, root.join(LISTEN));
	assert!(dir.join("0.parquet").exists());
	assert!(!root.join("dump-a").exists());
	assert!(bar.position() > 0);
}

#[test]
fn the_dump_with_the_latest_timestamp_is_the_one_moved_into_place() {
	let root = scratch::of("unpack", "latest");
	let older = root.join("dump-older");
	fs::create_dir_all(&older).unwrap();
	fs::write(older.join(STAMP), "20260705-000003\n").unwrap();
	fs::create_dir_all(root.join("unstamped")).unwrap();
	fs::write(root.join("a-file"), "").unwrap();
	archived(&root, TAR, "dump-newer", &stamped("20260712-000004\n"));

	let dir = unpack(&root.join(TAR), &root, &bar()).unwrap();

	assert_eq!(stamp_of(&dir), "20260712-000004\n");
	assert!(older.exists());
}

#[test]
fn a_dump_unpacked_before_is_replaced_by_the_new_one() {
	let root = scratch::of("unpack", "replaced");
	let stale = root.join(LISTEN);
	fs::create_dir_all(&stale).unwrap();
	fs::write(stale.join("stale"), "").unwrap();
	archived(&root, TAR, "dump-a", &stamped("20260712-000004\n"));

	let dir = unpack(&root.join(TAR), &root, &bar()).unwrap();

	assert!(!dir.join("stale").exists());
	assert!(dir.join("0.parquet").exists());
}

#[test]
fn an_archive_that_is_not_there_cannot_be_opened() {
	let root = scratch::of("unpack", "absent");

	let error = unpack(&root.join(TAR), &root, &bar()).unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot open {}", root.join(TAR).display())
	);
}

#[test]
fn an_archive_that_is_no_tar_cannot_be_unpacked() {
	let root = scratch::of("unpack", "garbage");
	fs::write(root.join(TAR), [b'x'; 1024]).unwrap();

	let error = unpack(&root.join(TAR), &root, &bar()).unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot unpack {}", root.join(TAR).display())
	);
}

#[test]
fn an_archive_holding_no_stamped_dump_directory_is_refused() {
	let root = scratch::of("unpack", "shapeless");
	archived(&root, TAR, "dump-a", &[("0.parquet", "")]);

	let error = unpack(&root.join(TAR), &root, &bar()).unwrap_err();

	assert_eq!(
		error.to_string(),
		"the listen archive held no dump directory"
	);
}

#[test]
fn a_root_that_cannot_be_listed_after_unpacking_is_reported() {
	let root = scratch::of("unpack", "unlisted");
	let outside = scratch::of("unpack", "unlisted_outside");
	archived(&outside, TAR, "dump-a", &stamped("20260712-000004\n"));
	let unreadable = Locked::unreadable(&root);

	let error = unpack(&outside.join(TAR), &root, &bar()).unwrap_err();

	drop(unreadable);
	assert_eq!(error.to_string(), format!("cannot list {}", root.display()));
}

#[test]
fn a_dump_unpacked_before_that_cannot_be_removed_is_reported() {
	let root = scratch::of("unpack", "stuck");
	let stuck = root.join(LISTEN).join("stuck");
	fs::create_dir_all(&stuck).unwrap();
	fs::write(stuck.join("file"), "").unwrap();
	archived(&root, TAR, "dump-a", &stamped("20260712-000004\n"));
	let locked = Locked::new(&stuck);

	let error = unpack(&root.join(TAR), &root, &bar()).unwrap_err();

	drop(locked);
	assert_eq!(
		error.to_string(),
		format!("cannot remove {}", root.join(LISTEN).display())
	);
}

#[test]
fn a_dump_that_cannot_be_moved_into_place_is_reported() {
	let root = scratch::of("unpack", "unmovable");
	symlink(root.join("nowhere"), root.join(LISTEN)).unwrap();
	archived(&root, TAR, "dump-a", &stamped("20260712-000004\n"));

	let error = unpack(&root.join(TAR), &root, &bar()).unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot move into {}", root.join(LISTEN).display())
	);
}
