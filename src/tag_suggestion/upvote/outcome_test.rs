use console::strip_ansi_codes;
use miette::miette;

use crate::tag_suggestion::upvote::outcome::Outcome;

fn said(outcome: Outcome) -> (String, String) {
	let mut out = Vec::new();
	let mut err = Vec::new();
	outcome.say(&mut out, &mut err).unwrap();

	(
		strip_ansi_codes(&String::from_utf8(out).unwrap()).into_owned(),
		strip_ansi_codes(&String::from_utf8(err).unwrap()).into_owned(),
	)
}

#[test]
fn an_upvote_that_went_out_or_was_never_asked_says_nothing() {
	assert_eq!(said(Outcome::Silent), (String::new(), String::new()));
}

#[test]
fn no_login_is_said_on_out() {
	assert_eq!(
		said(Outcome::NoLogin),
		(
			"upvote not submitted, no musicbrainz login\n".to_owned(),
			String::new()
		)
	);
}

#[test]
fn a_failure_is_said_on_err_with_its_cause() {
	let (out, err) = said(Outcome::Failed(miette!("offline")));

	assert_eq!(out, "");
	assert!(err.starts_with("upvote not submitted\n"));
	assert!(err.contains("offline"));
}
