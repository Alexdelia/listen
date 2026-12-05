use std::fs;

use crate::r#match::{output::entry::entry, test_support::Scratch};

const MBID: &str = "6a04afe4-cf2f-4052-a1e5-b6eea14eaefd";

#[test]
fn an_entry_is_appended_before_the_closing_bracket() {
	let scratch = Scratch::new("entry_appended");
	let declaration = scratch.path().join("listen.ron");
	fs::write(&declaration, "[\n\t(s: \"x\", q: 1, playlist: []),\n]\n").unwrap();

	entry(&declaration, MBID, Some(3)).unwrap();

	assert_eq!(
		fs::read_to_string(&declaration).unwrap(),
		format!(
			"[\n\t(s: \"x\", q: 1, playlist: []),\n\t(s: \"{MBID}\", q: 3, playlist: []),\n]\n"
		)
	);
}

#[test]
fn an_entry_without_a_q_is_appended_with_an_unknown_one() {
	let scratch = Scratch::new("entry_unknown_q");
	let declaration = scratch.path().join("listen.ron");
	fs::write(&declaration, "[\n]").unwrap();

	entry(&declaration, MBID, None).unwrap();

	assert_eq!(
		fs::read_to_string(&declaration).unwrap(),
		format!("[\n\t(s: \"{MBID}\", q: ?, playlist: []),\n]")
	);
}

#[test]
fn a_declaration_without_a_closing_bracket_is_an_error() {
	let scratch = Scratch::new("entry_unclosed");
	let declaration = scratch.path().join("listen.ron");
	fs::write(&declaration, "[\n").unwrap();

	let error = entry(&declaration, MBID, Some(3)).unwrap_err();

	assert_eq!(
		error.to_string(),
		format!(
			"cannot append entry: {} has no closing ]",
			declaration.display()
		)
	);
	assert_eq!(fs::read_to_string(&declaration).unwrap(), "[\n");
}

#[test]
fn a_missing_declaration_is_an_error() {
	let scratch = Scratch::new("entry_missing");
	let declaration = scratch.path().join("listen.ron");

	let error = entry(&declaration, MBID, Some(3)).unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot read {}", declaration.display())
	);
}

#[test]
fn a_declaration_that_cannot_be_written_is_an_error() {
	let scratch = Scratch::new("entry_unwritable");
	let declaration = scratch.path().join("listen.ron");
	fs::write(&declaration, "[]").unwrap();
	let mut read_only = fs::metadata(&declaration).unwrap().permissions();
	read_only.set_readonly(true);
	fs::set_permissions(&declaration, read_only).unwrap();

	let error = entry(&declaration, MBID, Some(3)).unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot write {}", declaration.display())
	);
}
