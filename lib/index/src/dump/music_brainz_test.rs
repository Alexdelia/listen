use std::{io, os::unix::process::ExitStatusExt, process::ExitStatus};

use crate::dump::music_brainz::unpacked;

fn exit(code: i32) -> ExitStatus {
	ExitStatus::from_raw(code << 8)
}

fn broken_pipe() -> io::Result<u64> {
	Err(io::Error::from(io::ErrorKind::BrokenPipe))
}

fn message(done: miette::Result<()>) -> String {
	done.err().map(|e| format!("{e:?}")).unwrap_or_default()
}

#[test]
fn a_tar_that_died_is_what_broke_the_pipe() {
	let said = message(unpacked(exit(2), broken_pipe(), "tar: unexpected eof"));

	assert!(said.contains("could not unpack"), "{said}");
}

#[test]
fn a_pipe_that_broke_on_its_own_is_still_reported() {
	let said = message(unpacked(exit(0), broken_pipe(), ""));

	assert!(said.contains("broken pipe"), "{said}");
}

#[test]
fn a_whole_archive_fed_to_a_happy_tar_is_unpacked() {
	assert!(unpacked(exit(0), Ok(1 << 20), "").is_ok());
}
