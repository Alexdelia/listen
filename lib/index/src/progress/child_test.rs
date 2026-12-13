use std::{io::Read, os::unix::process::ExitStatusExt as _, process::ExitStatus};

use indicatif::ProgressBar;
use listen_process::{
	Call, Stream,
	test_support::{Reply, Script, Spawned},
};

use crate::{
	progress::child::{complaint, follow, rsync, transferred},
	test_support::lost::Lost,
};

const EXIT_ONE: i32 = 1 << 8;
const HELP: &str = "the transfer resumes where it stopped, run it again";

fn spawned(status: i32, stdout: &[u8], stderr: &[u8]) -> Reply {
	Reply::Spawn(Spawned {
		status: ExitStatus::from_raw(status),
		stderr: stderr.to_vec(),
		stdout: stdout.to_vec(),
	})
}

fn piped(text: &'static [u8]) -> Box<dyn Read + Send> {
	Box::new(text)
}

fn bar() -> ProgressBar {
	let bar = ProgressBar::hidden();
	bar.set_length(1 << 20);

	bar
}

#[test]
fn a_progress_record_reports_the_bytes_transferred() {
	assert_eq!(
		transferred("  1,234,567,890  12%   45.67MB/s    0:01:23"),
		Some(1_234_567_890)
	);
}

#[test]
fn a_progress_record_without_separators_still_parses() {
	assert_eq!(transferred("204800 100% 1.00MB/s 0:00:01"), Some(204_800));
}

#[test]
fn a_progress_record_naming_its_unit_parses() {
	assert_eq!(
		transferred("      2,490,368B   0%   2.48MB/s    0:03:43"),
		Some(2_490_368)
	);
	assert_eq!(
		transferred("  9,196,535,808B  38%   2.90MB/s    1:11:11"),
		Some(9_196_535_808)
	);
}

#[test]
fn a_file_name_line_is_not_progress() {
	assert_eq!(transferred("listenbrainz-spark-dump-2593-full.tar"), None);
}

#[test]
fn the_rsync_preamble_is_not_progress() {
	assert_eq!(transferred("sending incremental file list"), None);
}

#[test]
fn an_empty_record_is_not_progress() {
	assert_eq!(transferred(""), None);
	assert_eq!(transferred("   "), None);
}

#[test]
fn a_size_alone_is_not_progress() {
	assert_eq!(transferred("1,234"), None);
}

#[test]
fn a_size_without_a_percentage_is_not_progress() {
	assert_eq!(transferred("1,234 something else"), None);
}

#[test]
fn a_transfer_carries_on_from_what_the_bar_already_reached() {
	let bar = bar();
	bar.set_position(4096);

	follow(
		&b"  2,048  50%  1.00MB/s 0:00:01\n"[..],
		&bar,
		bar.position(),
	);

	assert_eq!(bar.position(), 4096 + 2048);
}

#[test]
fn a_lone_transfer_starts_the_bar_where_it_stands() {
	let bar = bar();

	follow(
		&b"  2,048  50%  1.00MB/s 0:00:01\n"[..],
		&bar,
		bar.position(),
	);

	assert_eq!(bar.position(), 2048);
}

#[test]
fn a_record_that_is_not_progress_leaves_the_bar_where_it_stands() {
	let bar = bar();

	follow(&b"sending incremental file list\nfile.tar\n"[..], &bar, 0);

	assert_eq!(bar.position(), 0);
}

#[test]
fn what_a_program_complained_about_is_read_off_its_stderr() {
	let said = complaint(Some(piped(b"no such module\n"))).and_then(|read| read.join().ok());

	assert_eq!(said, Some("no such module".to_owned()));
}

#[test]
fn a_program_that_said_nothing_complains_of_nothing() {
	let said = complaint(Some(piped(b""))).and_then(|read| read.join().ok());

	assert_eq!(said, Some(String::new()));
}

#[test]
fn a_program_with_no_stderr_has_nothing_to_complain_through() {
	assert!(complaint(None).is_none());
}

#[test]
fn a_stderr_that_is_not_text_complains_of_nothing() {
	let said = complaint(Some(piped(&[0xff, 0xfe]))).and_then(|read| read.join().ok());

	assert_eq!(said, Some(String::new()));
}

#[test]
fn an_rsync_transfer_reports_each_record_to_the_bar() {
	let script = Script::new(vec![spawned(0, b"1,024  50%\r2,048 100%\n", b"")]);
	let bar = bar();

	rsync(&script, "rsync", &["--archive", "from", "to"], &bar).unwrap();

	assert_eq!(bar.position(), 2048);
	assert_eq!(
		script.calls(),
		vec![
			Call::new("rsync")
				.argument_list(["--archive", "from", "to"])
				.stdout(Stream::Piped)
				.stderr(Stream::Piped)
		]
	);
}

#[test]
fn an_rsync_transfer_resumes_from_the_position_the_bar_held() {
	let script = Script::new(vec![spawned(0, b"2,048 100%\n", b"")]);
	let bar = bar();
	bar.set_position(4096);

	rsync(&script, "rsync", &["from", "to"], &bar).unwrap();

	assert_eq!(bar.position(), 6144);
}

#[test]
fn an_rsync_that_fails_is_an_error_carrying_what_it_complained_of() {
	let script = Script::new(vec![spawned(EXIT_ONE, b"", b"no such module\n")]);

	let failed = rsync(&script, "rsync", &["from", "to"], &bar()).unwrap_err();

	assert_eq!(failed.to_string(), "rsync failed\nno such module");
	assert_eq!(failed.help().unwrap().to_string(), HELP);
}

#[test]
fn an_rsync_that_fails_without_a_readable_complaint_still_fails() {
	let script = Script::new(vec![spawned(EXIT_ONE, b"", &[0xff, 0xfe])]);

	let failed = rsync(&script, "rsync", &["from", "to"], &bar()).unwrap_err();

	assert_eq!(failed.to_string(), "rsync failed\n");
}

#[test]
fn an_rsync_that_cannot_start_says_which_program() {
	let script = Script::new(Vec::new());

	let failed = rsync(&script, "rsync", &["from", "to"], &bar()).unwrap_err();

	assert_eq!(failed.to_string(), "failed to execute rsync");
}

#[test]
fn an_rsync_that_cannot_be_waited_on_says_which_program() {
	let failed = rsync(&Lost, "rsync", &["from", "to"], &bar()).unwrap_err();

	assert_eq!(failed.to_string(), "failed to wait on rsync");
}
