use console::{Term, strip_ansi_codes};
use listen_agent::{CLIENT, test_support::Answer};
use listen_prompt::test_support::typing::typing;
use uuid::Uuid;

use crate::{
	tag_suggestion::{
		select::Suggestion,
		test_support::{Booth, GRANTED, absent, given, unreadable},
		upvote::{Credential, offer},
	},
	world::test_support::{RefusingOn, mute},
};

const LISTED: &str = "genre\n  vaporwave  50%  on musicbrainz\n  city pop   50%\n";

struct Offered {
	err: String,
	out: String,
	result: miette::Result<()>,
}

fn suggestion(name: &str, carried: bool) -> Suggestion {
	Suggestion {
		carried,
		name: name.to_owned(),
		score: 0.5,
	}
}

fn two() -> Vec<Suggestion> {
	vec![suggestion("vaporwave", true), suggestion("city pop", false)]
}

fn offered(
	booth: &Booth,
	suggestions: &[Suggestion],
	credential: Credential,
	term: &Term,
) -> Offered {
	let mut out = Vec::new();
	let mut err = Vec::new();

	let result = offer(
		Uuid::nil(),
		suggestions,
		&mut booth.ballot(credential, &mut out, &mut err, term),
	);

	Offered {
		err: strip_ansi_codes(&String::from_utf8(err).unwrap()).into_owned(),
		out: strip_ansi_codes(&String::from_utf8(out).unwrap()).into_owned(),
		result,
	}
}

#[test]
fn without_a_terminal_the_suggestions_are_only_listed() {
	let booth = Booth::new("offer_mute", Vec::new());

	let offered = offered(&booth, &two(), given(), &mute());

	offered.result.unwrap();
	assert_eq!(offered.out, LISTED);
	assert_eq!(booth.local.server.path_list(), Vec::<String>::new());
}

#[test]
fn without_musicbrainz_credentials_the_suggestions_are_only_listed() {
	let booth = Booth::new("offer_no_credential", Vec::new());
	let (_keyboard, term) = typing("").expect("the keystroke is typed");

	let offered = offered(&booth, &two(), absent(), &term);

	offered.result.unwrap();
	assert_eq!(offered.out, LISTED);
}

#[test]
fn nothing_to_suggest_is_said_without_asking() {
	let booth = Booth::new("offer_empty", Vec::new());
	let (_keyboard, term) = typing("").expect("the keystroke is typed");

	let offered = offered(&booth, &[], given(), &term);

	offered.result.unwrap();
	assert_eq!(offered.out, "genre  nothing to suggest\n");
}

#[test]
fn the_checked_genres_are_upvoted_on_musicbrainz_and_marked() {
	let booth = Booth::logged_in(
		"offer_upvoted",
		vec![Answer::new(200, GRANTED), Answer::new(200, b"")],
	);
	let (_keyboard, term) = typing("\x1b[B \n").expect("the keystroke is typed");

	let offered = offered(&booth, &two(), given(), &term);

	offered.result.unwrap();
	assert_eq!(
		offered.out,
		"genre\n  vaporwave  50%  on musicbrainz\n  city pop   50%  upvoted\n"
	);
	assert_eq!(
		booth.local.server.path_list(),
		[
			"/oauth2/token".to_owned(),
			format!("/ws/2/tag?client={CLIENT}")
		]
	);
	let body = &booth.local.server.body_list()[1];
	assert!(body.contains(&format!(
		"<recording id=\"{nil}\"><user-tag-list><user-tag vote=\"upvote\"><name>city pop</name></user-tag></user-tag-list></recording>",
		nil = Uuid::nil()
	)));
}

#[test]
fn nothing_checked_submits_nothing() {
	let booth = Booth::logged_in("offer_unchecked", Vec::new());
	let (_keyboard, term) = typing("\n").expect("the keystroke is typed");

	let offered = offered(&booth, &two(), given(), &term);

	offered.result.unwrap();
	assert_eq!(offered.out, LISTED);
	assert_eq!(booth.local.server.path_list(), Vec::<String>::new());
}

#[test]
fn a_declined_login_is_said_under_the_rows() {
	let booth = Booth::new("offer_declined_login", Vec::new());
	let (_keyboard, term) = typing(" \nn").expect("the keystroke is typed");

	let offered = offered(&booth, &two(), given(), &term);

	offered.result.unwrap();
	assert_eq!(
		offered.out,
		format!("{LISTED}upvote not submitted, no musicbrainz login\n")
	);
}

#[test]
fn a_refused_submission_is_said_on_err_under_the_rows() {
	let booth = Booth::logged_in(
		"offer_refused",
		vec![Answer::new(200, GRANTED), Answer::new(400, b"bad")],
	);
	let (_keyboard, term) = typing(" \n").expect("the keystroke is typed");

	let offered = offered(&booth, &two(), given(), &term);

	offered.result.unwrap();
	assert_eq!(offered.out, LISTED);
	assert!(offered.err.starts_with("upvote not submitted\n"));
	assert!(
		offered
			.err
			.contains("musicbrainz refused tag submission (400 Bad Request)")
	);
}

#[test]
fn credentials_that_cannot_be_read_are_an_error() {
	let booth = Booth::new("offer_unreadable_credential", Vec::new());
	let (_keyboard, term) = typing("").expect("the keystroke is typed");

	let offered = offered(&booth, &two(), unreadable(), &term);

	assert_eq!(
		offered.result.unwrap_err().to_string(),
		"unreadable credential"
	);
	assert_eq!(offered.out, "");
}

#[test]
fn a_checkbox_that_cannot_be_read_is_an_error() {
	let booth = Booth::new("offer_unread_checkbox", Vec::new());
	let (keyboard, term) = typing("").expect("the keystroke is typed");
	drop(keyboard);

	let offered = offered(&booth, &two(), given(), &term);

	let error = offered.result.unwrap_err();
	assert!(
		format!("{error:?}").contains("cannot read stdin"),
		"{error:?}"
	);
	assert_eq!(offered.out, "");
}

#[test]
fn rows_that_cannot_be_written_after_the_vote_are_an_error() {
	let booth = Booth::new("offer_unwritten", Vec::new());
	let (_keyboard, term) = typing("\n").expect("the keystroke is typed");
	let mut err = Vec::new();

	let error = offer(
		Uuid::nil(),
		&two(),
		&mut booth.ballot(given(), &mut RefusingOn("vaporwave"), &mut err, &term),
	)
	.unwrap_err();

	assert_eq!(error.to_string(), "refused");
}
