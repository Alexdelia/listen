use const_format::formatcp;

use crate::{
	declaration::{Entry, Source},
	outlier::interactive::apply::rewrite,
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

		let entry = entry_of(line).unwrap_or_else(|| panic!("entry does not parse: {line}"));

		assert_eq!(
			rewrite(line, entry.s, entry.q).ok(),
			Some(Some(line.to_owned())),
			"{line}"
		);
		checked += 1_usize;
	}

	assert!(checked > 0_usize);
}
