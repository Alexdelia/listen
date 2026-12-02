use std::process::{Command, Stdio};

use indicatif::ProgressBar;

use crate::progress::child::{complaint, follow, transferred};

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
fn a_size_without_a_percentage_is_not_progress() {
	assert_eq!(transferred("1,234 something else"), None);
}

#[test]
fn a_transfer_carries_on_from_what_the_bar_already_reached() {
	let bar = ProgressBar::hidden();
	bar.set_length(1 << 20);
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
	let bar = ProgressBar::hidden();
	bar.set_length(1 << 20);

	follow(
		&b"  2,048  50%  1.00MB/s 0:00:01\n"[..],
		&bar,
		bar.position(),
	);

	assert_eq!(bar.position(), 2048);
}

#[test]
fn what_a_program_complained_about_is_read_off_its_stderr() {
	let mut child = Command::new("sh")
		.args(["-c", "echo 'no such module' >&2"])
		.stderr(Stdio::piped())
		.spawn()
		.unwrap_or_else(|_| unreachable!());

	let complaint = complaint(&mut child).and_then(|read| read.join().ok());
	let _ = child.wait();

	assert_eq!(complaint, Some("no such module".to_string()));
}

#[test]
fn a_program_that_said_nothing_complains_of_nothing() {
	let mut child = Command::new("true")
		.stderr(Stdio::piped())
		.spawn()
		.unwrap_or_else(|_| unreachable!());

	let complaint = complaint(&mut child).and_then(|read| read.join().ok());
	let _ = child.wait();

	assert_eq!(complaint, Some(String::new()));
}
