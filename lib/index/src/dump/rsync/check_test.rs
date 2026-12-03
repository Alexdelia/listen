use std::{fs, path::PathBuf};

use listen_process::test_support::Script;

use crate::{
	dump::rsync::checked,
	test_support::{
		argument,
		reply::{failed, printed},
		said::said,
		scratch,
	},
};

const URL: &str = "rsync://host/module/dump/";
const SUMS: &str = "SHA256SUMS";

fn staged(tag: &str) -> PathBuf {
	let dir = scratch::of("check", tag);
	fs::write(dir.join(SUMS), "0123  dump.tar\n").unwrap();

	dir
}

#[test]
fn a_checked_download_fetches_its_checksum_verifies_it_and_forgets_it() {
	let dir = staged("whole");
	let script = Script::new(vec![printed(""), printed("dump.tar: OK\n")]);
	let mut err = Vec::new();

	checked(&script, &mut err, false, URL, &dir, SUMS).unwrap();

	let call_list = script.calls();
	assert_eq!(call_list[0].program(), "rsync");
	assert_eq!(
		argument::of(&call_list[0]),
		[
			"--quiet".to_owned(),
			format!("{URL}{SUMS}"),
			dir.join(SUMS).to_string_lossy().into_owned()
		]
	);
	assert_eq!(call_list[1].program(), "sha256sum");
	assert_eq!(call_list[1].dir_path(), Some(dir.as_path()));
	assert!(!dir.join(SUMS).exists());
	assert_eq!(said(&err), "");
}

#[test]
fn a_kept_checksum_stays_where_it_was_fetched_and_says_so() {
	let dir = staged("kept");
	let script = Script::new(vec![printed(""), printed("dump.tar: OK\n")]);
	let mut err = Vec::new();

	checked(&script, &mut err, true, URL, &dir, SUMS).unwrap();

	assert!(dir.join(SUMS).exists());
	assert_eq!(
		said(&err),
		format!(
			"DECLARATIVE_LISTEN_KEEP is set, keeping {}\n",
			dir.join(SUMS).display()
		)
	);
}

#[test]
fn a_checksum_that_does_not_match_keeps_the_fetched_checksum_file() {
	let dir = staged("mismatch");
	let script = Script::new(vec![printed(""), failed(1, "dump.tar: FAILED\n")]);
	let mut err = Vec::new();

	let error = checked(&script, &mut err, false, URL, &dir, SUMS).unwrap_err();

	assert_eq!(
		error.to_string(),
		"a downloaded archive does not match its published checksum"
	);
	assert!(dir.join(SUMS).exists());
}

#[test]
fn a_checksum_that_cannot_be_fetched_is_never_verified() {
	let dir = staged("unfetched");
	let script = Script::new(vec![failed(23, "no such file\n")]);
	let mut err = Vec::new();

	let error = checked(&script, &mut err, false, URL, &dir, SUMS).unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("rsync could not fetch {URL}{SUMS}\nno such file")
	);
	assert_eq!(script.calls().len(), 1);
}
