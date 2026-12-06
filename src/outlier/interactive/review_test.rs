use std::{
	fs,
	io::Write,
	ops::ControlFlow,
	os::unix::process::ExitStatusExt as _,
	process::{ExitStatus, Output},
};

use console::strip_ansi_codes;
use listen_process::test_support::{Reply, Script};
use listen_prompt::test_support::typing::typing;

use crate::{
	declaration::Source,
	outlier::{
		analyze::Record,
		interactive::{desk::Desk, play::Player, review::review},
		test_support::{Ground, record},
	},
	world::test_support::{Refusing, RefusingOn, mute},
};

const MBID: &str = "5ecaf4e8-c19d-4756-b697-20b8478b0c8c";
const PLAY_THEN_SKIP: &str = concat!("p", "n");

struct Reviewed {
	err: String,
	flow: miette::Result<ControlFlow<()>>,
	out: String,
}

fn plain(text: Vec<u8>) -> String {
	strip_ansi_codes(&String::from_utf8(text).unwrap()).into_owned()
}

fn declared(ground: &Ground) {
	ground.declare(&format!("[\n\t(s: \"{MBID}\", q: 4, playlist: []),\n]\n"));
}

fn reviewed_record() -> Record {
	record(MBID.parse::<Source>().unwrap())
}

fn reviewed_on(
	ground: &Ground,
	desk: &mut Desk<'_>,
	script: &Script,
) -> miette::Result<ControlFlow<()>> {
	review(
		desk,
		&ground.place(),
		&reviewed_record(),
		&mut Player::new(script, ground.recording()),
	)
}

fn reviewed_by(ground: &Ground, keystroke: &str, script: &Script) -> Reviewed {
	let (_keyboard, term) = typing(keystroke).expect("the keystroke is typed");
	let (mut out, mut err) = (Vec::new(), Vec::new());
	let flow = reviewed_on(
		ground,
		&mut Desk {
			err: &mut err,
			out: &mut out,
			term: &term,
		},
		script,
	);

	Reviewed {
		err: plain(err),
		flow,
		out: plain(out),
	}
}

fn reviewed(ground: &Ground, keystroke: &str) -> Reviewed {
	reviewed_by(ground, keystroke, &Script::new(Vec::new()))
}

fn refused(ground: &Ground, keystroke: &str, out: &mut dyn Write, err: &mut dyn Write) -> String {
	let (_keyboard, term) = typing(keystroke).expect("the keystroke is typed");

	reviewed_on(
		ground,
		&mut Desk {
			err,
			out,
			term: &term,
		},
		&Script::new(Vec::new()),
	)
	.unwrap_err()
	.to_string()
}

fn ok() -> Reply {
	Reply::Output(Output {
		status: ExitStatus::from_raw(0),
		stderr: Vec::new(),
		stdout: Vec::new(),
	})
}

#[test]
fn apply_writes_the_q_and_prints_it() {
	let ground = Ground::new("review_apply");
	declared(&ground);

	let done = reviewed(&ground, "3");

	assert_eq!(done.flow.unwrap(), ControlFlow::Continue(()));
	assert_eq!(
		fs::read_to_string(ground.declaration()).unwrap(),
		format!("[\n\t(s: \"{MBID}\", q: 3, playlist: []),\n]\n")
	);
	assert!(done.out.ends_with("\nq3\n"));
	assert_eq!(done.out.lines().count(), 2);
}

#[test]
fn skip_leaves_the_declaration() {
	let ground = Ground::new("review_skip");
	declared(&ground);

	let done = reviewed(&ground, "n");

	assert_eq!(done.flow.unwrap(), ControlFlow::Continue(()));
	assert_eq!(
		fs::read_to_string(ground.declaration()).unwrap(),
		format!("[\n\t(s: \"{MBID}\", q: 4, playlist: []),\n]\n")
	);
	assert_eq!(done.out.lines().count(), 1);
}

#[test]
fn quit_breaks_the_review() {
	let ground = Ground::new("review_quit");
	declared(&ground);

	assert_eq!(reviewed(&ground, "q").flow.unwrap(), ControlFlow::Break(()));
}

#[test]
fn play_failure_is_said_and_asked_again() {
	let ground = Ground::new("review_play");
	declared(&ground);

	let done = reviewed(&ground, PLAY_THEN_SKIP);

	assert_eq!(done.flow.unwrap(), ControlFlow::Continue(()));
	assert!(done.err.contains("cannot resolve"));
	assert_eq!(done.out.lines().count(), 2);
}

#[test]
fn a_q_for_a_recording_not_declared_is_an_error() {
	let ground = Ground::new("review_undeclared");

	let error = reviewed(&ground, "3").flow.unwrap_err();

	assert!(error.to_string().starts_with("cannot set q: "));
}

#[test]
fn a_play_that_works_is_asked_again_silently() {
	let ground = Ground::new("review_played");
	declared(&ground);
	fs::write(ground.recording().join(format!("{MBID}.mp3")), b"").unwrap();
	let script = Script::new(vec![ok(), ok(), ok(), ok()]);

	let done = reviewed_by(&ground, PLAY_THEN_SKIP, &script);

	assert_eq!(done.flow.unwrap(), ControlFlow::Continue(()));
	assert_eq!(done.err, "");
	assert_eq!(script.calls().len(), 4);
	assert_eq!(done.out.lines().count(), 2);
}

#[test]
fn a_line_that_cannot_be_written_stops_the_review() {
	let ground = Ground::new("review_line_refused");
	declared(&ground);

	assert_eq!(
		refused(&ground, "n", &mut Refusing, &mut Vec::new()),
		"refused"
	);
}

#[test]
fn a_q_that_cannot_be_said_stops_the_review() {
	let ground = Ground::new("review_q_refused");
	declared(&ground);

	assert_eq!(
		refused(&ground, "3", &mut RefusingOn("q3"), &mut Vec::new()),
		"refused"
	);
}

#[test]
fn a_play_failure_that_cannot_be_said_stops_the_review() {
	let ground = Ground::new("review_play_refused");
	declared(&ground);

	assert_eq!(
		refused(&ground, "p", &mut Vec::new(), &mut Refusing),
		"refused"
	);
}

#[test]
fn no_terminal_stops_the_review() {
	let ground = Ground::new("review_no_terminal");
	declared(&ground);
	let term = mute();

	let error = reviewed_on(
		&ground,
		&mut Desk {
			err: &mut Vec::new(),
			out: &mut Vec::new(),
			term: &term,
		},
		&Script::new(Vec::new()),
	)
	.unwrap_err();

	assert_eq!(error.to_string(), "no terminal to read apply from");
}
