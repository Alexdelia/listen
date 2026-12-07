use std::{fs, os::unix::fs::PermissionsExt as _};

use const_format::formatcp;

use crate::{
	declaration::{Entry, Source},
	outlier::{
		interactive::apply::{rewrite, set_q},
		test_support::Ground,
	},
};

const ABC: &str = "abcabcab-abca-abca-abca-abcabcabcabc";
const OTHER: &str = "99999999-9999-9999-9999-999999999999";

fn id(mbid: &str) -> Source {
	mbid.parse().unwrap_or_default()
}

#[test]
fn rewrite_pretty_entry() {
	assert_eq!(
		rewrite(
			formatcp!("\t(s: \"{ABC}\", q: 4, playlist: [\"charged\"]),"),
			id(ABC),
			1
		)
		.ok(),
		Some(Some(format!(
			"\t(s: \"{ABC}\", q: 1, playlist: [\"charged\"]),"
		)))
	);
}

#[test]
fn rewrite_normalizes_odd_spacing() {
	assert_eq!(
		rewrite(formatcp!("\t(s:\"{ABC}\",q:2,playlist:[]),"), id(ABC), 3).ok(),
		Some(Some(format!("\t(s: \"{ABC}\", q: 3, playlist: []),")))
	);
}

#[test]
fn other_mbid_is_left_alone() {
	assert_eq!(
		rewrite(
			formatcp!("\t(s: \"{ABC}\", q: 4, playlist: []),"),
			id(OTHER),
			1
		)
		.ok(),
		Some(None)
	);
}

#[test]
fn comment_is_left_alone() {
	assert_eq!(
		rewrite(
			formatcp!("\t// (s: \"{ABC}\", q: 2, playlist: []),"),
			id(ABC),
			1
		)
		.ok(),
		Some(None)
	);
}

#[test]
fn bracket_is_left_alone() {
	assert_eq!(rewrite("[", id(ABC), 1).ok(), Some(None));
}

fn entry_of(line: &str) -> Option<Entry> {
	let trimmed = line.trim();
	ron::from_str(trimmed.strip_suffix(',').unwrap_or(trimmed)).ok()
}

#[test]
fn every_listen_ron_entry_rewrites_to_itself() {
	let mut checked = 0_usize;

	for line in include_str!("../../../listen.ron").lines() {
		if !line.trim().starts_with('(') {
			continue;
		}

		let entry = entry_of(line).expect("every entry line of listen.ron parses");

		assert_eq!(
			rewrite(line, entry.source, entry.quality).ok(),
			Some(Some(line.to_owned())),
			"{line}"
		);
		checked += 1_usize;
	}

	assert!(checked > 0_usize);
}

fn declaration(ground: &Ground) -> String {
	fs::read_to_string(ground.declaration()).unwrap()
}

#[test]
fn set_q_rewrites_only_the_first_match_and_keeps_the_final_newline() {
	let ground = Ground::new("apply_first");
	ground.declare(formatcp!(
		"[\n\t(s: \"{ABC}\", q: 4, playlist: []),\n\t(s:\"{ABC}\",q:4,playlist:[]),\n]\n"
	));

	set_q(ground.declaration(), id(ABC), 1).unwrap();

	assert_eq!(
		declaration(&ground),
		format!("[\n\t(s: \"{ABC}\", q: 1, playlist: []),\n\t(s:\"{ABC}\",q:4,playlist:[]),\n]\n")
	);
}

#[test]
fn set_q_adds_no_final_newline_the_file_did_not_have() {
	let ground = Ground::new("apply_no_newline");
	ground.declare(formatcp!("[\n\t(s: \"{ABC}\", q: 4, playlist: []),\n]"));

	set_q(ground.declaration(), id(ABC), 0).unwrap();

	assert_eq!(
		declaration(&ground),
		format!("[\n\t(s: \"{ABC}\", q: 0, playlist: []),\n]")
	);
}

#[test]
fn missing_mbid_is_an_error() {
	let ground = Ground::new("apply_missing");
	ground.declare(formatcp!("[\n\t(s: \"{ABC}\", q: 4, playlist: []),\n]\n"));

	let error = set_q(ground.declaration(), id(OTHER), 1).unwrap_err();

	assert_eq!(
		error.to_string(),
		format!(
			"cannot set q: {OTHER} not found in {}",
			ground.declaration().display()
		)
	);
	assert!(declaration(&ground).contains("q: 4"));
}

#[test]
fn a_declaration_that_cannot_be_read_is_an_error() {
	let ground = Ground::new("apply_unread");
	fs::remove_file(ground.declaration()).unwrap();

	let error = set_q(ground.declaration(), id(ABC), 1).unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot read {}", ground.declaration().display())
	);
}

#[test]
fn a_declaration_that_cannot_be_written_is_an_error() {
	let ground = Ground::new("apply_unwritten");
	ground.declare(formatcp!("[\n\t(s: \"{ABC}\", q: 4, playlist: []),\n]\n"));
	fs::set_permissions(ground.declaration(), fs::Permissions::from_mode(0o444)).unwrap();

	let error = set_q(ground.declaration(), id(ABC), 1).unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot write {}", ground.declaration().display())
	);
}
