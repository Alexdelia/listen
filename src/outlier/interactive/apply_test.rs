use const_format::formatcp;

use crate::{declaration::Source, outlier::interactive::apply::rewrite};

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
