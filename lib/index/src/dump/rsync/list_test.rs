use listen_process::test_support::Script;

use crate::{
	dump::rsync::list::{Entry, beneath, biggest, list, parse},
	test_support::reply::{failed, printed},
};

const URL: &str = "rsync://host/module/";
const LISTING: &str = "\
receiving file list ... done
drwxr-xr-x 4,096 2026/07/16 19:49:39 .
-rw-r--r-- 100 2026/07/16 19:30:43 small.tar
-rw-r--r-- 205,073,162,240 2026/07/16 19:30:43 big.tar
-rw-r--r-- 4,000 2026/07/16 19:30:43 notes.txt
";

fn pair(entry_list: &[Entry]) -> Vec<(&str, u64)> {
	entry_list
		.iter()
		.map(|entry| (entry.name.as_str(), entry.size))
		.collect()
}

#[test]
fn a_listing_line_yields_a_name_and_a_size() {
	let parsed = parse("-rw-r--r-- 205,073,162,240 2026/07/16 19:30:43 dump.tar");

	assert_eq!(
		parsed.as_ref().map(|entry| entry.name.as_str()),
		Some("dump.tar")
	);
	assert_eq!(parsed.map(|entry| entry.size), Some(205_073_162_240));
}

#[test]
fn a_directory_line_yields_its_name() {
	let parsed = parse("drwxr-xr-x 4,096 2026/07/16 19:59:37 listenbrainz-dump-2593-full");

	assert_eq!(
		parsed.map(|entry| entry.name),
		Some("listenbrainz-dump-2593-full".to_owned())
	);
}

#[test]
fn the_current_and_parent_directory_are_skipped() {
	assert!(parse("drwxr-xr-x 4,096 2026/07/16 19:49:39 .").is_none());
	assert!(parse("drwxr-xr-x 4,096 2026/07/16 19:49:39 ..").is_none());
}

#[test]
fn a_short_line_is_not_a_listing() {
	assert!(parse("").is_none());
	assert!(parse("receiving file list ... done").is_none());
}

#[test]
fn a_line_whose_size_is_not_a_number_is_not_a_listing() {
	assert!(parse("-rw-r--r-- many 2026/07/16 19:30:43 dump.tar").is_none());
}

#[test]
fn a_line_with_only_a_mode_is_not_a_listing() {
	assert!(parse("-rw-r--r--").is_none());
}

#[test]
fn a_line_cut_after_the_size_date_or_time_is_not_a_listing() {
	assert!(parse("-rw-r--r-- 100").is_none());
	assert!(parse("-rw-r--r-- 100 2026/07/16").is_none());
	assert!(parse("-rw-r--r-- 100 2026/07/16 19:30:43").is_none());
}

#[test]
fn a_listing_keeps_every_entry_rsync_printed() {
	let script = Script::new(vec![printed(LISTING)]);

	let entry_list = list(&script, URL).unwrap();

	assert_eq!(
		pair(&entry_list),
		[
			("small.tar", 100),
			("big.tar", 205_073_162_240),
			("notes.txt", 4_000)
		]
	);
	let call = script.calls().remove(0);
	assert_eq!(call.program(), "rsync");
	assert_eq!(call.argument_slice(), ["--list-only", URL]);
}

#[test]
fn a_listing_that_rsync_refuses_is_an_error() {
	let script = Script::new(vec![failed(23, "no such module\n")]);

	let error = list(&script, URL).err().unwrap();

	assert_eq!(
		error.to_string(),
		"rsync could not list rsync://host/module/\nno such module"
	);
}

#[test]
fn a_recursive_listing_only_includes_the_pattern_it_was_given() {
	let script = Script::new(vec![printed(LISTING)]);

	let entry_list = beneath(&script, URL, "*.tar").unwrap();

	assert_eq!(entry_list.len(), 3);
	assert_eq!(
		script.calls().remove(0).argument_slice(),
		[
			"--list-only",
			"--recursive",
			"--include=*/",
			"--include=*.tar",
			"--exclude=*",
			URL
		]
	);
}

#[test]
fn the_biggest_entry_of_an_extension_is_the_one_picked() {
	let script = Script::new(vec![printed(LISTING)]);

	let picked = biggest(&script, URL, ".tar").unwrap();

	assert_eq!(
		(picked.name.as_str(), picked.size),
		("big.tar", 205_073_162_240)
	);
}

#[test]
fn an_extension_nothing_carries_has_no_biggest_entry() {
	let script = Script::new(vec![printed(LISTING)]);

	let error = biggest(&script, URL, ".zst").err().unwrap();

	assert_eq!(error.to_string(), "no .zst inside rsync://host/module/");
}

#[test]
fn a_biggest_entry_cannot_be_picked_from_a_listing_that_failed() {
	let script = Script::new(Vec::new());

	let error = biggest(&script, URL, ".tar").err().unwrap();

	assert!(error.to_string().starts_with("failed to execute rsync"));
}
