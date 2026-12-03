use std::{
	fs::{self, File},
	io::Write as _,
	path::Path,
};

use console::Term;
use listen_prompt::test_support::pty_as_stdin::pty_as_stdin;

use crate::{
	test_support::scratch_dir::ScratchDir,
	username::{read, resolve},
};

const REMEMBERED_NOTICE: &str = " is the name remembered, \
	which is the listener an index build calls its own \
	and leaves out of what it recommends\n";

fn typing(keystroke: &str) -> (File, Term) {
	console::set_colors_enabled(false);
	let (mut keyboard, term) = pty_as_stdin().expect("pty becomes stdin");
	keyboard
		.write_all(keystroke.as_bytes())
		.expect("keystroke is written");

	(keyboard, term)
}

fn resolved(dir: &Path, keystroke: &str, username: Option<&str>) -> (String, String) {
	let (_keyboard, term) = typing(keystroke);
	let mut out = Vec::new();

	let name = resolve(dir, &term, &mut out, username).expect("resolves");

	(name, String::from_utf8(out).expect("out is utf8"))
}

fn remembering(scratch: &ScratchDir, name: &str) {
	fs::write(scratch.path().join("username"), name).expect("a remembered name");
}

#[test]
fn a_given_name_is_stored_when_none_was_remembered() {
	let scratch = ScratchDir::new("username_first");

	let (name, out) = resolved(scratch.path(), "", Some("alice"));

	assert_eq!(name, "alice");
	assert_eq!(out, "");
	assert_eq!(
		read(scratch.path()).expect("read"),
		Some("alice".to_owned())
	);
}

#[test]
fn a_given_name_equal_to_the_remembered_one_asks_nothing() {
	let scratch = ScratchDir::new("username_same");
	remembering(&scratch, "alice");

	let (name, out) = resolved(scratch.path(), "", Some("alice"));

	assert_eq!(name, "alice");
	assert_eq!(out, "");
	assert_eq!(
		read(scratch.path()).expect("read"),
		Some("alice".to_owned())
	);
}

#[test]
fn a_different_given_name_replaces_the_remembered_one_on_yes() {
	let scratch = ScratchDir::new("username_replace");
	remembering(&scratch, "alice");

	let (name, out) = resolved(scratch.path(), "y", Some("bob"));

	assert_eq!(name, "bob");
	assert_eq!(out, format!("\nalice{REMEMBERED_NOTICE}"));
	assert_eq!(read(scratch.path()).expect("read"), Some("bob".to_owned()));
}

#[test]
fn a_different_given_name_leaves_the_remembered_one_on_no() {
	let scratch = ScratchDir::new("username_keep");
	remembering(&scratch, "alice");

	let (name, out) = resolved(scratch.path(), "n", Some("bob"));

	assert_eq!(name, "bob");
	assert_eq!(out, format!("\nalice{REMEMBERED_NOTICE}"));
	assert_eq!(
		read(scratch.path()).expect("read"),
		Some("alice".to_owned())
	);
}

#[test]
fn the_remembered_name_answers_when_none_is_given() {
	let scratch = ScratchDir::new("username_cached");
	remembering(&scratch, "alice");
	let (keyboard, term) = typing("");
	drop(keyboard);
	let mut out = Vec::new();

	let name = resolve(scratch.path(), &term, &mut out, None).expect("no prompt is needed");

	assert_eq!(name, "alice");
	assert_eq!(out, b"");
}

#[test]
fn a_name_typed_when_none_is_given_or_remembered_is_returned_and_stored() {
	let scratch = ScratchDir::new("username_typed");

	let (name, out) = resolved(scratch.path(), "carol\n", None);

	assert_eq!(name, "carol");
	assert_eq!(out, "");
	assert_eq!(
		read(scratch.path()).expect("read"),
		Some("carol".to_owned())
	);
}

#[test]
fn nothing_is_remembered_in_an_empty_cache_directory() {
	let scratch = ScratchDir::new("username_empty");

	assert_eq!(read(scratch.path()).expect("read"), None);
}

#[test]
fn a_notice_that_cannot_be_written_is_an_error() {
	let scratch = ScratchDir::new("username_refused");
	remembering(&scratch, "alice");
	let (_keyboard, term) = typing("y");
	let mut no_room: &mut [u8] = &mut [];

	let error = resolve(scratch.path(), &term, &mut no_room, Some("bob")).expect_err("refused");

	assert_eq!(error.to_string(), "failed to write whole buffer");
	assert_eq!(
		read(scratch.path()).expect("read"),
		Some("alice".to_owned())
	);
}

#[test]
fn a_remembered_name_that_cannot_be_read_stops_a_given_name() {
	let scratch = ScratchDir::new("username_unreadable_given");
	fs::create_dir_all(scratch.path().join("username")).expect("a directory");
	let (_keyboard, term) = typing("");

	let error =
		resolve(scratch.path(), &term, &mut Vec::new(), Some("bob")).expect_err("unreadable");

	assert_eq!(
		error.to_string(),
		format!("cannot read {}", scratch.path().join("username").display())
	);
}

#[test]
fn a_remembered_name_that_cannot_be_read_stops_the_lookup() {
	let scratch = ScratchDir::new("username_unreadable_lookup");
	fs::create_dir_all(scratch.path().join("username")).expect("a directory");
	let (_keyboard, term) = typing("");

	let error = resolve(scratch.path(), &term, &mut Vec::new(), None).expect_err("unreadable");

	assert_eq!(
		error.to_string(),
		format!("cannot read {}", scratch.path().join("username").display())
	);
}

#[test]
fn a_closed_terminal_cannot_take_a_typed_name() {
	let scratch = ScratchDir::new("username_closed_terminal");
	let (keyboard, term) = typing("");
	drop(keyboard);

	let error = resolve(scratch.path(), &term, &mut Vec::new(), None).expect_err("no terminal");

	assert_eq!(error.to_string(), "cannot read stdin");
}

#[test]
fn a_typed_name_that_cannot_be_stored_is_an_error() {
	let scratch = ScratchDir::new("username_unstorable");
	let blocker = scratch.path().join("blocker");
	fs::write(&blocker, "").expect("a file");
	let (_keyboard, term) = typing("carol\n");

	let error = resolve(&blocker, &term, &mut Vec::new(), None).expect_err("unstorable");

	assert_eq!(
		error.to_string(),
		format!("cannot create {}", blocker.display())
	);
}
