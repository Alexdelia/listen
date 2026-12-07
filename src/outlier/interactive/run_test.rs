use std::io::Write;

use console::{Term, strip_ansi_codes};
use listen_process::test_support::Script;
use listen_prompt::test_support::typing::typing;

use crate::{
	declaration::Source,
	outlier::{
		analyze::{Analysis, Record},
		interactive::{desk::Desk, run::run},
		test_support::{Ground, analysis, record, undeclared},
	},
	world::test_support::{RefusingOn, mute},
};

fn ran_into(out: &mut dyn Write, term: &Term, analysis: &Analysis) -> miette::Result<()> {
	let ground = Ground::new("interactive_run");

	run(
		&mut Desk {
			err: &mut Vec::new(),
			out,
			term,
		},
		&Script::new(Vec::new()),
		&ground.place(),
		analysis,
		"rob",
	)
}

fn ran(term: &Term, analysis: &Analysis) -> String {
	let mut out = Vec::new();
	ran_into(&mut out, term, analysis).unwrap();

	strip_ansi_codes(&String::from_utf8(out).unwrap()).into_owned()
}

fn refused_on(word: &'static str, analysis: &Analysis) -> String {
	ran_into(&mut RefusingOn(word), &mute(), analysis)
		.unwrap_err()
		.to_string()
}

fn unlistened() -> Record {
	Record {
		listen: 0,
		..record(Source::from_u128(1))
	}
}

#[test]
fn no_outlier_prints_none_then_the_undeclared() {
	let said = ran(&mute(), &analysis(Vec::new(), undeclared(1)));

	assert!(said.contains("\n0 outlier\nnone\n\n1 listen not in file\n"));
}

#[test]
fn quit_stops_before_the_undeclared() {
	let (_keyboard, term) = typing("q").expect("the keystroke is typed");

	let said = ran(
		&term,
		&analysis(vec![record(Source::from_u128(1))], undeclared(1)),
	);

	assert!(said.contains("1 outlier\n"));
	assert!(!said.contains("listen not in file"));
}

#[test]
fn an_outlier_never_listened_is_not_asked_about() {
	let said = ran(&mute(), &analysis(vec![unlistened()], undeclared(0)));

	assert!(!said.contains("none\n\n0 listen"));
	assert!(said.ends_with("\n0 listen not in file\nnone\n"));
}

#[test]
fn a_skip_moves_on_to_the_undeclared() {
	let (_keyboard, term) = typing("n").expect("the keystroke is typed");

	let said = ran(
		&term,
		&analysis(vec![record(Source::from_u128(1))], undeclared(1)),
	);

	assert!(said.contains("1 listen not in file"));
}

#[test]
fn each_part_of_the_summary_that_cannot_be_written_stops_the_run() {
	let empty = analysis(Vec::new(), undeclared(0));

	for word in ["matched", "median", "outlier", "none"] {
		assert_eq!(refused_on(word, &empty), "refused", "{word}");
	}
}

#[test]
fn an_outlier_with_no_terminal_to_ask_stops_the_run() {
	let error = ran_into(
		&mut Vec::new(),
		&mute(),
		&analysis(vec![record(Source::from_u128(1))], undeclared(0)),
	)
	.unwrap_err();

	assert_eq!(error.to_string(), "no terminal to read apply from");
}
