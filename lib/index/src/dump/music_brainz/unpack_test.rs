use std::{fs, io, os::unix::process::ExitStatusExt as _, process::ExitStatus};

use indicatif::ProgressBar;
use listen_process::{Stream, test_support::Script};

use crate::{
	dump::{
		music_brainz::unpack::{unpack, unpacked},
		test_support::{ARCHIVE_BODY, staged},
	},
	test_support::{
		lost::Lost,
		reply::{printed, spawned},
	},
};

fn exit(code: i32) -> ExitStatus {
	ExitStatus::from_raw(code << 8)
}

fn broken_pipe() -> io::Result<u64> {
	Err(io::Error::from(io::ErrorKind::BrokenPipe))
}

fn message(done: miette::Result<()>) -> String {
	done.err()
		.map_or_else(String::new, |error| format!("{error:?}"))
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
	unpacked(exit(0), Ok(1 << 20_u32), "").unwrap();
}

#[test]
fn the_archive_is_fed_to_tar_which_extracts_the_two_tables() {
	let dump = staged("unpack_fed");
	let script = Script::new(vec![spawned(0, "", "")]);
	let bar = ProgressBar::hidden();

	let table = unpack(&script, &dump.root, &bar).unwrap();

	assert_eq!(table, dump.root.join("mb"));
	let call = script.calls().remove(0);
	assert_eq!(call.program(), "tar");
	assert_eq!(
		call.argument_slice(),
		[
			"--extract",
			"--bzip2",
			"--file",
			"-",
			"--directory",
			&table.to_string_lossy(),
			"--strip-components=1",
			"--wildcards",
			"*/artist",
			"*/l_artist_artist"
		]
	);
	assert_eq!(call.stdin_stream(), Some(Stream::Piped));
	assert_eq!(call.stdout_stream(), Some(Stream::Null));
	assert_eq!(call.stderr_stream(), Some(Stream::Piped));
	assert_eq!(script.fed(), [ARCHIVE_BODY.to_vec()]);
	assert_eq!(bar.position(), u64::try_from(ARCHIVE_BODY.len()).unwrap());
}

#[test]
fn a_tar_that_fails_says_what_it_complained_of() {
	let dump = staged("unpack_failed");
	let script = Script::new(vec![spawned(2, "", "tar: unexpected eof\n")]);

	let error = unpack(&script, &dump.root, &ProgressBar::hidden()).unwrap_err();

	assert_eq!(
		error.to_string(),
		"tar could not unpack mbdump.tar.bz2\ntar: unexpected eof"
	);
}

#[test]
fn a_tar_that_cannot_start_is_reported() {
	let dump = staged("unpack_unstarted");

	let error = unpack(&Script::new(Vec::new()), &dump.root, &ProgressBar::hidden()).unwrap_err();

	assert_eq!(error.to_string(), "failed to execute tar");
}

#[test]
fn a_tar_that_cannot_be_waited_on_is_reported() {
	let dump = staged("unpack_lost");

	let error = unpack(&Lost, &dump.root, &ProgressBar::hidden()).unwrap_err();

	assert_eq!(error.to_string(), "failed to wait on tar");
}

#[test]
fn a_run_that_replies_with_the_wrong_kind_cannot_start_tar() {
	let dump = staged("unpack_wrong");
	let script = Script::new(vec![printed("")]);

	let error = unpack(&script, &dump.root, &ProgressBar::hidden()).unwrap_err();

	assert_eq!(error.to_string(), "failed to execute tar");
}

#[test]
fn an_archive_that_is_not_there_cannot_be_opened() {
	let dump = staged("unpack_absent");
	fs::remove_file(dump.root.join("mbdump.tar.bz2")).unwrap();
	let script = Script::new(vec![spawned(0, "", "")]);

	let error = unpack(&script, &dump.root, &ProgressBar::hidden()).unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot open {}", dump.root.join("mbdump.tar.bz2").display())
	);
}

#[test]
fn a_directory_that_cannot_be_made_is_reported_before_tar_runs() {
	let dump = staged("unpack_blocked");
	fs::remove_dir_all(dump.root.join("mb")).unwrap();
	fs::write(dump.root.join("mb"), "").unwrap();
	let script = Script::new(vec![spawned(0, "", "")]);

	let error = unpack(&script, &dump.root, &ProgressBar::hidden()).unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot create {}", dump.root.join("mb").display())
	);
	assert_eq!(script.calls(), Vec::new());
}

#[test]
fn a_table_tar_did_not_leave_is_missing_from_the_archive() {
	let dump = staged("unpack_missing");
	fs::remove_file(dump.root.join("mb").join("artist")).unwrap();
	let script = Script::new(vec![spawned(0, "", "")]);

	let error = unpack(&script, &dump.root, &ProgressBar::hidden()).unwrap_err();

	assert_eq!(error.to_string(), "artist is not in mbdump.tar.bz2");
}

#[test]
fn the_second_table_missing_is_missing_from_the_archive_too() {
	let dump = staged("unpack_missing_second");
	fs::remove_file(dump.root.join("mb").join("l_artist_artist")).unwrap();
	let script = Script::new(vec![spawned(0, "", "")]);

	let error = unpack(&script, &dump.root, &ProgressBar::hidden()).unwrap_err();

	assert_eq!(
		error.to_string(),
		"l_artist_artist is not in mbdump.tar.bz2"
	);
}
