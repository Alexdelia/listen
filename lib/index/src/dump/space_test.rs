use std::{fs, path::Path};

use crate::{
	dump::space::{free, require, unpacking},
	test_support::scratch,
};

const ABSENT: &str = "/nowhere/at/all";

#[test]
fn a_mounted_directory_reports_its_free_space() {
	let dir = scratch::of("space", "free");

	assert!(free(&dir).unwrap() > 0);
}

#[test]
fn an_absent_directory_cannot_be_measured() {
	let error = free(Path::new(ABSENT)).unwrap_err();

	assert!(
		error
			.to_string()
			.starts_with("could not measure the free space of /nowhere/at/all\n"),
		"{error}"
	);
}

#[test]
fn what_fits_is_not_refused() {
	let dir = scratch::of("space", "fits");

	require(&dir, 1).unwrap();
}

#[test]
fn what_cannot_fit_is_refused() {
	let dir = scratch::of("space", "refused");

	let error = require(&dir, u64::MAX).unwrap_err();

	assert!(
		error
			.to_string()
			.starts_with("the dump needs 16.00 EiB at peak, "),
		"{error}"
	);
}

#[test]
fn a_directory_that_cannot_be_measured_refuses_what_it_was_asked_to_hold() {
	let error = require(Path::new(ABSENT), 1).unwrap_err();

	assert!(
		error.to_string().starts_with("could not measure"),
		"{error}"
	);
}

#[test]
fn an_untouched_dump_needs_the_archive_twice() {
	assert_eq!(unpacking(Path::new("/nowhere/absent.tar"), 191), 382);
}

#[test]
fn a_resumed_download_needs_what_is_not_on_disk_yet() {
	let dir = scratch::of("space", "resumed");
	let tar = dir.join("resumed.tar");
	fs::write(&tar, b"1234567890").unwrap();

	assert_eq!(unpacking(&tar, 100), 190);
}

#[test]
fn a_download_larger_than_the_peak_needs_nothing_more() {
	let dir = scratch::of("space", "whole");
	let tar = dir.join("whole.tar");
	fs::write(&tar, b"1234567890").unwrap();

	assert_eq!(unpacking(&tar, 2), 0);
}

#[test]
fn a_size_too_big_to_double_saturates_instead_of_overflowing() {
	assert_eq!(
		unpacking(Path::new("/nowhere/absent.tar"), u64::MAX),
		u64::MAX
	);
}
