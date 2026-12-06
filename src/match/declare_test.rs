use std::fs;

use console::strip_ansi_codes;
use listen_prompt::test_support::typing::typing;

use crate::{
	declaration::Q_MAX,
	r#match::{
		declare::{Answer, answer, declare, hint},
		desk::Desk,
	},
	test_support::Scratch,
	world::test_support::{Refusing, mute},
};

const MBID: &str = "6a04afe4-cf2f-4052-a1e5-b6eea14eaefd";

#[test]
fn enter_alone_declares_with_an_unknown_q() {
	assert_eq!(answer(""), Ok(Answer::Declare(None)));
	assert_eq!(answer("Y"), Ok(Answer::Declare(None)));
}

#[test]
fn a_typed_q_declares_with_it() {
	assert_eq!(answer("0"), Ok(Answer::Declare(Some(0))));
	assert_eq!(answer("4"), Ok(Answer::Declare(Some(Q_MAX))));
}

#[test]
fn answering_no_declines() {
	assert_eq!(answer("n"), Ok(Answer::Decline));
	assert_eq!(answer("No"), Ok(Answer::Decline));
}

#[test]
fn an_answer_reads_back_as_what_it_declares() {
	let read = |answer: Answer| strip_ansi_codes(&answer.to_string()).into_owned();

	assert_eq!(read(Answer::Declare(None)), "yes");
	assert_eq!(read(Answer::Declare(Some(3))), "q3");
	assert_eq!(read(Answer::Decline), "no");
}

#[test]
fn the_hint_offers_yes_no_and_every_q() {
	assert_eq!(strip_ansi_codes(&hint()), "[Y/n/0/1/2/3/4]");
}

#[test]
fn a_q_out_of_range_or_anything_else_is_refused() {
	let refusal = |input: &str| {
		Err(format!(
			"expected y, n or a q in 0..={Q_MAX}, not '{input}'"
		))
	};

	assert_eq!(answer("5"), refusal("5"));
	assert_eq!(answer("-1"), refusal("-1"));
	assert_eq!(answer("q3"), refusal("q3"));
}

fn declared_in(
	name: &str,
	content: &str,
	keystroke: &str,
	recommend: bool,
) -> (miette::Result<bool>, String, String) {
	let scratch = Scratch::new(name);
	let declaration = scratch.path().join("listen.ron");
	fs::write(&declaration, content).unwrap();
	let (_keyboard, term) = typing(keystroke).expect("the keystroke is typed");
	let mut out = Vec::new();

	let declared = declare(
		&mut Desk {
			declaration: &declaration,
			out: &mut out,
			recommend,
			term: &term,
		},
		MBID,
	);

	(
		declared,
		strip_ansi_codes(&String::from_utf8(out).unwrap()).into_owned(),
		fs::read_to_string(&declaration).unwrap(),
	)
}

fn entry_with(quality: &str) -> String {
	format!("[\n\t(s: \"{MBID}\", q: {quality}, playlist: []),\n]")
}

#[test]
fn an_mbid_already_declared_says_its_q_and_writes_nothing() {
	let (declared, out, content) = declared_in("already", &entry_with("2"), "", true);

	assert!(declared.unwrap());
	assert_eq!(out, "already declared q2\n");
	assert_eq!(content, entry_with("2"));
}

#[test]
fn an_mbid_already_declared_without_a_q_says_it_unknown() {
	let (declared, out, _content) = declared_in("already_unknown", &entry_with("?"), "", false);

	assert!(declared.unwrap());
	assert_eq!(out, "already declared q?\n");
}

#[test]
fn outside_recommend_an_entry_is_appended_with_an_unknown_q() {
	let (declared, out, content) = declared_in("unprompted", "[\n]", "", false);

	assert!(declared.unwrap());
	assert_eq!(out, "");
	assert_eq!(content, entry_with("?"));
}

#[test]
fn under_recommend_yes_appends_an_unknown_q() {
	let (declared, _out, content) = declared_in("prompted_yes", "[\n]", "y\n", true);

	assert!(declared.unwrap());
	assert_eq!(content, entry_with("?"));
}

#[test]
fn under_recommend_a_typed_q_is_appended() {
	let (declared, _out, content) = declared_in("prompted_q", "[\n]", "3\n", true);

	assert!(declared.unwrap());
	assert_eq!(content, entry_with("3"));
}

#[test]
fn under_recommend_no_declines_and_writes_nothing() {
	let (declared, _out, content) = declared_in("prompted_no", "[\n]", "n\n", true);

	assert!(!declared.unwrap());
	assert_eq!(content, "[\n]");
}

#[test]
fn a_declaration_without_a_closing_bracket_is_an_error() {
	let (declared, _out, _content) = declared_in("unclosed", "[\n", "", false);

	assert!(
		declared
			.unwrap_err()
			.to_string()
			.starts_with("cannot append entry")
	);
}

#[test]
fn a_missing_declaration_is_an_error() {
	let scratch = Scratch::new("declare_missing");
	let declaration = scratch.path().join("listen.ron");
	let term = mute();

	let error = declare(
		&mut Desk {
			declaration: &declaration,
			out: &mut Vec::new(),
			recommend: false,
			term: &term,
		},
		MBID,
	)
	.unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot read {}", declaration.display())
	);
}

#[test]
fn an_already_declared_line_refused_is_an_error() {
	let scratch = Scratch::new("declare_refused");
	let declaration = scratch.path().join("listen.ron");
	fs::write(&declaration, entry_with("2")).unwrap();
	let term = mute();

	let error = declare(
		&mut Desk {
			declaration: &declaration,
			out: &mut Refusing,
			recommend: false,
			term: &term,
		},
		MBID,
	)
	.unwrap_err();

	assert_eq!(error.to_string(), "refused");
}

#[test]
fn a_q_asked_off_a_terminal_is_an_error_and_writes_nothing() {
	let scratch = Scratch::new("declare_mute");
	let declaration = scratch.path().join("listen.ron");
	fs::write(&declaration, "[\n]").unwrap();
	let term = mute();

	let declared = declare(
		&mut Desk {
			declaration: &declaration,
			out: &mut Vec::new(),
			recommend: true,
			term: &term,
		},
		MBID,
	);

	assert_eq!(declared.unwrap_err().to_string(), "cannot read stdin");
	assert_eq!(fs::read_to_string(&declaration).unwrap(), "[\n]");
}
