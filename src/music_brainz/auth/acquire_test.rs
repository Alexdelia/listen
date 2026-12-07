use std::{
	fs, os::unix::process::ExitStatusExt as _, path::Path, process::ExitStatus, time::Duration,
};

use listen_agent::test_support::Answer;
use listen_cache::json;
use listen_process::test_support::{Reply, Script};
use listen_prompt::test_support::typing::typing;

use crate::{
	endpoint::test_support::Local,
	music_brainz::auth::{
		Client, SCOPE, acquire,
		held::keep,
		stored::{Kept, Stored, path, store, stored},
		token::Token,
	},
	test_support::Scratch,
	world::test_support::Refusing,
};

const GRANTED: &[u8] = br#"{"access_token":"A","refresh_token":"R","expires_in":3600}"#;
const REJECTED: &[u8] = br#"{"error":"invalid_grant"}"#;

fn client() -> Client {
	Client {
		id: String::from("id"),
		secret: String::from("secret"),
	}
}

fn browser() -> Script {
	Script::new(vec![Reply::Status(ExitStatus::from_raw(0))])
}

fn text(err: Vec<u8>) -> String {
	String::from_utf8(err).expect("the writer holds text")
}

fn keeps_refresh(root: &Path, expected: &str) -> bool {
	matches!(stored(root), Ok(Kept::Refresh(refresh)) if refresh == expected)
}

#[test]
fn a_token_already_held_is_handed_back_without_a_request() {
	let local = Local::in_turn(Vec::new());
	let scratch = Scratch::new("acquire_held");
	let (_keyboard, term) = typing("").expect("the keystroke is typed");
	keep(
		local.clock.as_ref(),
		&Token {
			access: String::from("held"),
			lasts: Some(Duration::from_secs(3600)),
			refresh: None,
		},
	);

	let access = acquire(
		&local.remote(),
		&client(),
		scratch.path(),
		&mut Vec::new(),
		&mut Vec::new(),
		&term,
		&browser(),
	)
	.expect("the held token is handed back");

	assert_eq!(access.as_deref(), Some("held"));
	assert_eq!(local.server.path_list(), Vec::<String>::new());
}

#[test]
fn a_stored_refresh_token_is_exchanged_then_the_new_token_is_stored_and_held() {
	let local = Local::in_turn(vec![Answer::new(200, GRANTED)]);
	let scratch = Scratch::new("acquire_refresh");
	let (_keyboard, term) = typing("").expect("the keystroke is typed");
	store(scratch.path(), "old").expect("the old token is stored");
	let mut err = Vec::<u8>::new();

	let first = acquire(
		&local.remote(),
		&client(),
		scratch.path(),
		&mut Vec::new(),
		&mut err,
		&term,
		&browser(),
	)
	.expect("the refresh is answered");
	let second = acquire(
		&local.remote(),
		&client(),
		scratch.path(),
		&mut Vec::new(),
		&mut err,
		&term,
		&browser(),
	)
	.expect("the held token is handed back");

	assert_eq!(first.as_deref(), Some("A"));
	assert_eq!(second.as_deref(), Some("A"));
	assert!(keeps_refresh(scratch.path(), "R"));
	assert_eq!(local.server.path_list().len(), 1);
	assert_eq!(err, Vec::<u8>::new());
}

#[test]
fn a_login_that_expired_says_so_and_asks_for_a_new_one() {
	let local = Local::in_turn(vec![Answer::new(400, REJECTED)]);
	let scratch = Scratch::new("acquire_expired");
	let (_keyboard, term) = typing("n").expect("the keystroke is typed");
	store(scratch.path(), "old").expect("the old token is stored");
	let mut err = Vec::<u8>::new();

	let access = acquire(
		&local.remote(),
		&client(),
		scratch.path(),
		&mut Vec::new(),
		&mut err,
		&term,
		&browser(),
	)
	.expect("a declined login");

	assert_eq!(access, None);
	assert_eq!(text(err), "musicbrainz login expired, logging in again\n");
}

#[test]
fn a_login_granted_another_scope_says_so_and_asks_for_a_new_one() {
	let local = Local::in_turn(Vec::new());
	let scratch = Scratch::new("acquire_outscoped");
	let (_keyboard, term) = typing("n").expect("the keystroke is typed");
	json::write(
		&path(scratch.path()),
		&Stored {
			scope: String::from("rating"),
			refresh: String::from("old"),
		},
	)
	.expect("the old token is planted");
	let mut err = Vec::<u8>::new();

	let access = acquire(
		&local.remote(),
		&client(),
		scratch.path(),
		&mut Vec::new(),
		&mut err,
		&term,
		&browser(),
	)
	.expect("a declined login");

	assert_eq!(access, None);
	assert_eq!(
		text(err),
		format!("musicbrainz login predates the \"{SCOPE}\" scope, logging in again\n")
	);
	assert_eq!(local.server.path_list(), Vec::<String>::new());
}

#[test]
fn no_login_at_all_asks_for_one_without_a_word() {
	let local = Local::in_turn(Vec::new());
	let scratch = Scratch::new("acquire_nothing");
	let (_keyboard, term) = typing("n").expect("the keystroke is typed");
	let mut err = Vec::<u8>::new();

	let access = acquire(
		&local.remote(),
		&client(),
		scratch.path(),
		&mut Vec::new(),
		&mut err,
		&term,
		&browser(),
	)
	.expect("a declined login");

	assert_eq!(access, None);
	assert_eq!(err, Vec::<u8>::new());
}

#[test]
fn a_login_made_through_the_browser_is_stored_and_held() {
	let local = Local::in_turn(vec![Answer::new(200, GRANTED)]);
	let scratch = Scratch::new("acquire_login");
	let (_keyboard, term) = typing(concat!("y", "the-code\n")).expect("the keystroke is typed");
	let mut out = Vec::<u8>::new();

	let access = acquire(
		&local.remote(),
		&client(),
		scratch.path(),
		&mut out,
		&mut Vec::new(),
		&term,
		&browser(),
	)
	.expect("the login is made");

	assert_eq!(access.as_deref(), Some("A"));
	assert!(keeps_refresh(scratch.path(), "R"));
	assert_ne!(out, Vec::<u8>::new());
}

#[test]
fn a_token_granted_with_no_refresh_token_stores_nothing_and_is_still_handed_back() {
	let local = Local::in_turn(vec![Answer::new(200, br#"{"access_token":"A"}"#)]);
	let scratch = Scratch::new("acquire_no_refresh");
	let (_keyboard, term) = typing(concat!("y", "the-code\n")).expect("the keystroke is typed");

	let access = acquire(
		&local.remote(),
		&client(),
		scratch.path(),
		&mut Vec::new(),
		&mut Vec::new(),
		&term,
		&browser(),
	)
	.expect("the login is made");

	assert_eq!(access.as_deref(), Some("A"));
	assert!(!path(scratch.path()).exists());
}

#[test]
fn a_refresh_refused_for_any_other_reason_is_an_error() {
	let local = Local::in_turn(vec![Answer::new(500, b"broken")]);
	let scratch = Scratch::new("acquire_refresh_refused");
	let (_keyboard, term) = typing("").expect("the keystroke is typed");
	store(scratch.path(), "old").expect("the old token is stored");

	let error = acquire(
		&local.remote(),
		&client(),
		scratch.path(),
		&mut Vec::new(),
		&mut Vec::new(),
		&term,
		&browser(),
	)
	.expect_err("a refusal is an error");

	assert!(
		error
			.to_string()
			.starts_with("musicbrainz oauth refused the request (500")
	);
}

#[test]
fn a_token_file_that_cannot_be_read_is_an_error() {
	let local = Local::in_turn(Vec::new());
	let scratch = Scratch::new("acquire_unreadable");
	let (_keyboard, term) = typing("").expect("the keystroke is typed");
	fs::create_dir_all(path(scratch.path())).expect("a dir stands where the file belongs");

	let error = acquire(
		&local.remote(),
		&client(),
		scratch.path(),
		&mut Vec::new(),
		&mut Vec::new(),
		&term,
		&browser(),
	)
	.expect_err("an unreadable token file is an error");

	assert!(error.to_string().starts_with("cannot read "));
}

#[test]
fn a_refresh_token_that_cannot_be_stored_is_an_error() {
	let local = Local::in_turn(vec![Answer::new(200, GRANTED)]);
	let scratch = Scratch::new("acquire_unstorable");
	let (_keyboard, term) = typing(concat!("y", "the-code\n")).expect("the keystroke is typed");
	let root = scratch.path().join("root");
	fs::write(&root, "a file").expect("the file is planted");

	let error = acquire(
		&local.remote(),
		&client(),
		&root,
		&mut Vec::new(),
		&mut Vec::new(),
		&term,
		&browser(),
	)
	.expect_err("a cache root that is a file cannot hold a token");

	assert!(error.to_string().contains("cannot"));
}

#[test]
fn a_login_that_cannot_be_made_is_an_error() {
	let local = Local::in_turn(Vec::new());
	let scratch = Scratch::new("acquire_login_failed");
	let (_keyboard, term) = typing("y").expect("the keystroke is typed");

	let error = acquire(
		&local.remote(),
		&client(),
		scratch.path(),
		&mut Refusing,
		&mut Vec::new(),
		&term,
		&browser(),
	)
	.expect_err("a refusing writer ends the login");

	assert_eq!(error.to_string(), "refused");
}

#[test]
fn an_expired_login_that_cannot_be_said_is_an_error() {
	let local = Local::in_turn(vec![Answer::new(400, REJECTED)]);
	let scratch = Scratch::new("acquire_expired_unsaid");
	let (_keyboard, term) = typing("").expect("the keystroke is typed");
	store(scratch.path(), "old").expect("the old token is stored");

	let error = acquire(
		&local.remote(),
		&client(),
		scratch.path(),
		&mut Vec::new(),
		&mut Refusing,
		&term,
		&browser(),
	)
	.expect_err("a refusing writer fails");

	assert_eq!(error.to_string(), "refused");
}

#[test]
fn a_login_granted_another_scope_that_cannot_be_said_is_an_error() {
	let local = Local::in_turn(Vec::new());
	let scratch = Scratch::new("acquire_outscoped_unsaid");
	let (_keyboard, term) = typing("").expect("the keystroke is typed");
	json::write(
		&path(scratch.path()),
		&Stored {
			scope: String::from("rating"),
			refresh: String::from("old"),
		},
	)
	.expect("the old token is planted");

	let error = acquire(
		&local.remote(),
		&client(),
		scratch.path(),
		&mut Vec::new(),
		&mut Refusing,
		&term,
		&browser(),
	)
	.expect_err("a refusing writer fails");

	assert_eq!(error.to_string(), "refused");
}
