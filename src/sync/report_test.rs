use std::collections::HashMap;

use console::strip_ansi_codes;

use crate::{
	declaration::Source,
	sync::{
		filter::{GroupedEntry, SyncEntry},
		report::report,
		test_support::source,
	},
	world::test_support::{Refusing, RefusingOn},
};

fn entry(add: &[Source], remove: &[Source]) -> SyncEntry {
	SyncEntry {
		add: add.to_vec(),
		remove: remove.to_vec(),
	}
}

fn many(first: u128) -> Vec<Source> {
	(first..).take(5).map(source).collect()
}

fn grouped(fs: SyncEntry) -> GroupedEntry<SyncEntry> {
	GroupedEntry {
		fs,
		playlist: HashMap::new(),
		quality: HashMap::new(),
	}
}

fn reported(sync: &GroupedEntry<SyncEntry>) -> (String, bool) {
	let mut out = Vec::new();
	let removed = report(&mut out, sync).expect("the report is written");

	(
		strip_ansi_codes(&String::from_utf8(out).expect("the report is text")).into_owned(),
		removed,
	)
}

#[test]
fn nothing_changed_says_nothing_and_removes_nothing() {
	assert_eq!(
		reported(&grouped(SyncEntry::default())),
		(String::new(), false)
	);
}

#[test]
fn a_few_files_are_listed_one_by_one() {
	let sync = grouped(entry(&[source(1), source(2)], &[source(3)]));

	assert_eq!(
		reported(&sync),
		(
			format!(
				"file:\n+ {one}\n+ {two}\n- {three}\n",
				one = source(1),
				two = source(2),
				three = source(3)
			),
			true
		)
	);
}

#[test]
fn files_over_the_limit_are_counted() {
	let sync = grouped(entry(&many(10), &many(20)));

	assert_eq!(
		reported(&sync),
		(String::from("file:\n+ 5 entry\n- 5 entry\n"), true)
	);
}

#[test]
fn only_added_files_remove_nothing() {
	let sync = grouped(entry(&many(10), &[]));

	assert_eq!(reported(&sync), (String::from("file:\n+ 5 entry\n"), false));
}

#[test]
fn the_q_section_is_sorted_by_q_and_skips_what_is_unchanged() {
	let mut sync = grouped(SyncEntry::default());
	sync.quality = HashMap::from([
		(2, entry(&[source(1)], &[])),
		(1, SyncEntry::default()),
		(0, entry(&[], &[source(2)])),
	]);

	assert_eq!(
		reported(&sync),
		(
			format!(
				"\n# q\n0:\n- {two}\n2:\n+ {one}\n",
				one = source(1),
				two = source(2)
			),
			true
		)
	);
}

#[test]
fn the_playlist_section_is_sorted_by_name() {
	let mut sync = grouped(SyncEntry::default());
	sync.playlist = HashMap::from([
		(String::from("b"), entry(&[source(1)], &[])),
		(String::from("a"), entry(&[source(2)], &[])),
	]);

	assert_eq!(
		reported(&sync),
		(
			format!(
				"\n# playlist\na:\n+ {two}\nb:\n+ {one}\n",
				one = source(1),
				two = source(2)
			),
			false
		)
	);
}

#[test]
fn a_section_with_nothing_changed_has_no_header() {
	let mut sync = grouped(SyncEntry::default());
	sync.quality = HashMap::from([(3, SyncEntry::default())]);
	sync.playlist = HashMap::from([(String::from("a"), SyncEntry::default())]);

	assert_eq!(reported(&sync), (String::new(), false));
}

#[test]
fn a_refused_file_title_is_an_error() {
	let sync = grouped(entry(&[source(1)], &[]));

	assert_eq!(
		report(&mut Refusing, &sync)
			.expect_err("a refused write is an error")
			.to_string(),
		"refused"
	);
}

#[test]
fn a_refused_line_is_an_error() {
	let sync = grouped(entry(&[source(1)], &[]));

	assert_eq!(
		report(&mut RefusingOn("+ "), &sync)
			.expect_err("a refused write is an error")
			.to_string(),
		"refused"
	);
}

#[test]
fn a_refused_count_is_an_error() {
	let sync = grouped(entry(&many(10), &[]));

	assert_eq!(
		report(&mut RefusingOn("entry"), &sync)
			.expect_err("a refused write is an error")
			.to_string(),
		"refused"
	);
}

#[test]
fn a_refused_q_header_is_an_error() {
	let mut sync = grouped(SyncEntry::default());
	sync.quality = HashMap::from([(2, entry(&[source(1)], &[]))]);

	assert_eq!(
		report(&mut RefusingOn("\n# "), &sync)
			.expect_err("a refused write is an error")
			.to_string(),
		"refused"
	);
}

#[test]
fn a_refused_playlist_title_is_an_error() {
	let mut sync = grouped(SyncEntry::default());
	sync.playlist = HashMap::from([(String::from("refused"), entry(&[source(1)], &[]))]);

	assert_eq!(
		report(&mut RefusingOn("refused"), &sync)
			.expect_err("a refused write is an error")
			.to_string(),
		"refused"
	);
}

#[test]
fn a_refused_removal_line_is_an_error() {
	let sync = grouped(entry(&[], &[source(1)]));

	assert_eq!(
		report(&mut RefusingOn("- "), &sync)
			.expect_err("a refused write is an error")
			.to_string(),
		"refused"
	);
}
