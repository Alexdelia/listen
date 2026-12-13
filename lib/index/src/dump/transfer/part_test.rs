use std::{fs, path::Path, slice};

use crate::test_support::scratch;

use super::part::{Part, adopt, beside, of};

fn parts(archive: &Path) -> Vec<Part> {
	of(archive, &[0..4, 4..9])
}

#[test]
fn a_part_is_named_beside_the_archive_with_its_index() {
	let archive = Path::new("/cache/dump/dump.tar");

	assert_eq!(
		beside(archive, ".part0"),
		Path::new("/cache/dump/dump.tar.part0")
	);
	assert_eq!(
		parts(archive)[1].path,
		Path::new("/cache/dump/dump.tar.part1")
	);
}

#[test]
fn a_part_holds_the_span_it_was_given() {
	let archive = Path::new("/cache/dump/dump.tar");

	assert_eq!(parts(archive)[1].span, 4..9);
}

#[test]
fn a_missing_part_holds_nothing() {
	let dir = scratch::of("transfer_part", "missing");
	let span_list = slice::from_ref(&(0..4));
	let part = of(&dir.join("a.tar"), span_list);

	assert_eq!(part[0].len(), 0);
}

#[test]
fn a_part_is_cut_back_to_a_shorter_length() {
	let dir = scratch::of("transfer_part", "truncate");
	let span_list = slice::from_ref(&(0..10));
	let part = of(&dir.join("a.tar"), span_list);
	fs::write(&part[0].path, b"0123456789").unwrap();

	part[0].truncate(4).unwrap();

	assert_eq!(fs::read(&part[0].path).unwrap(), b"0123");
}

#[test]
fn a_missing_part_is_left_alone_by_a_cut() {
	let dir = scratch::of("transfer_part", "cut_missing");
	let span_list = slice::from_ref(&(0..10));
	let part = of(&dir.join("a.tar"), span_list);

	part[0].truncate(0).unwrap();

	assert!(!part[0].path.exists());
}

#[test]
fn a_leftover_archive_becomes_the_first_part() {
	let dir = scratch::of("transfer_part", "adopt");
	let archive = dir.join("a.tar");
	fs::write(&archive, b"0123").unwrap();
	let span_list = slice::from_ref(&(0..10));
	let part = of(&archive, span_list);

	assert_eq!(adopt(&archive, &part[0]).unwrap(), 4);
	assert!(!archive.exists());
	assert_eq!(fs::read(&part[0].path).unwrap(), b"0123");
}

#[test]
fn a_leftover_bigger_than_the_first_part_is_cut_at_its_end() {
	let dir = scratch::of("transfer_part", "adopt_cut");
	let archive = dir.join("a.tar");
	fs::write(&archive, b"0123456789").unwrap();
	let part = of(&archive, &[0..4, 4..10]);

	assert_eq!(adopt(&archive, &part[0]).unwrap(), 4);
	assert_eq!(fs::read(&part[0].path).unwrap(), b"0123");
}

#[test]
fn adopting_nothing_takes_nothing() {
	let dir = scratch::of("transfer_part", "adopt_nothing");
	let archive = dir.join("a.tar");
	let span_list = slice::from_ref(&(0..10));
	let part = of(&archive, span_list);

	assert_eq!(adopt(&archive, &part[0]).unwrap(), 0);
	assert!(!part[0].path.exists());
}
