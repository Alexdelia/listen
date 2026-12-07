use std::{
	os::unix::process::ExitStatusExt as _,
	path::Path,
	process::{ExitStatus, Output},
	time::{Duration, SystemTime},
};

use listen_clock::test_support::Manual;
use listen_process::{
	Call,
	test_support::{Reply, Script},
};

use crate::{
	declaration::Source,
	outlier::age::{added::days_since_added, since::SECOND_PER_DAY},
};

const MBID: &str = "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa";
const PATH: &str = "/declaration/listen.ron";
const FAILED: i32 = 256;

fn replying(status: i32, stdout: &str, stderr: &str) -> Script {
	Script::new(vec![Reply::Output(Output {
		status: ExitStatus::from_raw(status),
		stdout: stdout.as_bytes().to_vec(),
		stderr: stderr.as_bytes().to_vec(),
	})])
}

fn clock_at(second: u64) -> Manual {
	Manual::at(
		SystemTime::UNIX_EPOCH
			.checked_add(Duration::from_secs(second))
			.expect("a time after the epoch"),
	)
}

#[test]
fn the_age_of_an_entry_is_the_days_since_the_commit_that_added_it() {
	let script = replying(
		0,
		&format!("100000\n+\t(s: \"{MBID}\", q: 4, playlist: []),\n"),
		"",
	);
	let clock = clock_at(100_000 + 5 * SECOND_PER_DAY);

	let age = days_since_added(&script, &clock, Path::new(PATH)).unwrap();

	let mbid: Source = MBID.parse().unwrap();
	assert_eq!(age.get(&mbid), Some(&5));
}

#[test]
fn the_log_is_asked_oldest_first_with_the_patch_of_the_declaration() {
	let script = replying(0, "", "");

	let age = days_since_added(&script, &clock_at(0), Path::new(PATH)).unwrap();

	assert!(age.is_empty());
	assert_eq!(
		script.calls(),
		[Call::new("git")
			.argument_list(["log", "--reverse", "--format=%ct", "-p", "--"])
			.argument(PATH)]
	);
}

#[test]
fn a_git_that_fails_says_for_which_declaration_with_what_it_complained_of() {
	let script = replying(FAILED, "", "fatal: not a git repository");

	let error = days_since_added(&script, &clock_at(0), Path::new(PATH)).unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("git log failed for {PATH}\nfatal: not a git repository")
	);
}

#[test]
fn a_git_that_cannot_run_is_reported() {
	let error =
		days_since_added(&Script::new(Vec::new()), &clock_at(0), Path::new(PATH)).unwrap_err();

	assert_eq!(error.to_string(), "failed to execute git log");
}

#[test]
fn a_clock_before_the_epoch_stops_the_age() {
	let clock = Manual::at(
		SystemTime::UNIX_EPOCH
			.checked_sub(Duration::from_secs(1))
			.expect("a time before the epoch"),
	);

	let error = days_since_added(&replying(0, "", ""), &clock, Path::new(PATH)).unwrap_err();

	assert_eq!(error.to_string(), "system clock is before the unix epoch");
}
