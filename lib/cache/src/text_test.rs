use std::{fs, path::Path};

use crate::{
	test_support::scratch_dir::ScratchDir,
	text::{append, read, write},
};

#[test]
fn a_missing_file_reads_nothing() {
	let scratch = ScratchDir::new("text_missing");

	assert_eq!(
		read(&scratch.path().join("absent")).expect("a missing file is fine"),
		None
	);
}

#[test]
fn a_blank_file_reads_nothing() {
	let scratch = ScratchDir::new("text_blank");
	let file = scratch.path().join("blank");
	fs::write(&file, " \n\t\n").expect("a file");

	assert_eq!(read(&file).expect("read"), None);
}

#[test]
fn what_was_written_reads_back_trimmed_and_the_parents_are_created() {
	let scratch = ScratchDir::new("text_round_trip");
	let file = scratch.path().join("deep").join("note");

	write(&file, "  hello \n").expect("written");

	assert_eq!(read(&file).expect("read"), Some("hello".to_owned()));
}

#[test]
fn every_append_adds_a_line_and_creates_the_parents() {
	let scratch = ScratchDir::new("text_append");
	let file = scratch.path().join("deep").join("log");

	append(&file, "one").expect("first line");
	append(&file, "two").expect("second line");

	assert_eq!(fs::read_to_string(&file).expect("read"), "one\ntwo\n");
}

#[test]
fn a_directory_cannot_be_read_as_text() {
	let scratch = ScratchDir::new("text_read_directory");

	let error = read(scratch.path()).expect_err("a directory is not a file");

	assert_eq!(
		error.to_string(),
		format!("cannot read {}", scratch.path().display())
	);
}

#[test]
fn a_directory_cannot_be_written_as_text() {
	let scratch = ScratchDir::new("text_write_directory");

	let error = write(scratch.path(), "x").expect_err("a directory is not a file");

	assert_eq!(
		error.to_string(),
		format!("cannot write {}", scratch.path().display())
	);
}

#[test]
fn a_directory_cannot_be_appended_to() {
	let scratch = ScratchDir::new("text_append_directory");

	let error = append(scratch.path(), "x").expect_err("a directory is not a file");

	assert_eq!(
		error.to_string(),
		format!("cannot open {}", scratch.path().display())
	);
}

#[test]
fn a_full_device_cannot_take_an_appended_line() {
	let error = append(Path::new("/dev/full"), "x").expect_err("a full device refuses");

	assert_eq!(error.to_string(), "cannot write /dev/full");
}

#[test]
fn a_text_below_a_file_cannot_be_prepared() {
	let scratch = ScratchDir::new("text_below_file");
	let blocker = scratch.path().join("blocker");
	fs::write(&blocker, "").expect("a file");

	let error = write(&blocker.join("note"), "x").expect_err("a file has no children");

	assert_eq!(
		error.to_string(),
		format!("cannot create {}", blocker.display())
	);
}

#[test]
fn an_appended_line_below_a_file_cannot_be_prepared() {
	let scratch = ScratchDir::new("text_append_below_file");
	let blocker = scratch.path().join("blocker");
	fs::write(&blocker, "").expect("a file");

	let error = append(&blocker.join("log"), "x").expect_err("a file has no children");

	assert_eq!(
		error.to_string(),
		format!("cannot create {}", blocker.display())
	);
}
