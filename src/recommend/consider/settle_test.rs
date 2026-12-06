use std::{
	io::Write,
	ops::ControlFlow,
	sync::{Arc, Mutex},
};

use async_std::task::block_on;
use console::strip_ansi_codes;
use listen_prompt::test_support::typing::typing;
use miette::miette;

use crate::{
	declaration::Source,
	recommend::{
		consider::{
			settle::{Step, settle},
			test_support::{NOW, clock_at, reading},
		},
		recommendation::{Origin, Recommendation},
	},
	world::test_support::Refusing,
};

type Log = Arc<Mutex<Vec<&'static str>>>;

struct Outcome {
	err: String,
	log: Vec<&'static str>,
	out: String,
	result: miette::Result<ControlFlow<()>>,
}

struct Driven {
	log: Vec<&'static str>,
	result: miette::Result<ControlFlow<()>>,
}

impl Outcome {
	fn error(self) -> String {
		self.result.expect_err("a failure").to_string()
	}

	fn flow(&self) -> &ControlFlow<()> {
		self.result.as_ref().expect("a flow")
	}
}

fn recommendation() -> Recommendation {
	Recommendation {
		mbid: Source::from_bytes([7; 16]),
		origin: Origin::CollaborativeFiltering {
			latest_listened_at: None,
			position: 4,
			score: 0.5,
		},
	}
}

fn note(log: &Log, step: &'static str) {
	log.lock().unwrap().push(step);
}

fn step<'step>(
	log: &Log,
	run: Result<bool, &'static str>,
	declare: &'step mut (dyn FnMut() -> miette::Result<bool> + Send),
	decline: &'step mut (dyn FnMut() -> miette::Result<()> + Send),
) -> Step<'step> {
	let run_log = Arc::clone(log);

	Step {
		declare,
		decline,
		run: Box::pin(async move {
			note(&run_log, "run");
			run.map_err(|failure| miette!("{failure}"))
		}),
	}
}

fn drive(
	out: &mut (dyn Write + Send),
	err: &mut (dyn Write + Send),
	run: Result<bool, &'static str>,
	declare: Result<bool, &'static str>,
	decline: Result<(), &'static str>,
	keystroke: &str,
) -> Driven {
	let (_keyboard, term) = typing(keystroke).expect("the keystroke is typed");
	let log = Log::default();
	let (declare_log, decline_log) = (Arc::clone(&log), Arc::clone(&log));

	let result = block_on(settle(
		out,
		err,
		&term,
		3,
		recommendation(),
		&reading(&clock_at(NOW)),
		step(
			&log,
			run,
			&mut || {
				note(&declare_log, "declare");
				declare.map_err(|failure| miette!("{failure}"))
			},
			&mut || {
				note(&decline_log, "decline");
				decline.map_err(|failure| miette!("{failure}"))
			},
		),
	));

	Driven {
		log: log.lock().unwrap().clone(),
		result,
	}
}

fn settled(
	run: Result<bool, &'static str>,
	declare: Result<bool, &'static str>,
	decline: Result<(), &'static str>,
	keystroke: &str,
) -> Outcome {
	let (mut out, mut err) = (Vec::new(), Vec::new());
	let driven = drive(&mut out, &mut err, run, declare, decline, keystroke);

	Outcome {
		err: String::from_utf8(err).expect("utf8"),
		log: driven.log,
		out: strip_ansi_codes(&String::from_utf8(out).expect("utf8")).into_owned(),
		result: driven.result,
	}
}

#[test]
fn a_declared_match_goes_on_without_declining_or_complaining() {
	let outcome = settled(Ok(true), Ok(false), Ok(()), "y");

	assert_eq!(outcome.log, ["run"]);
	assert_eq!(outcome.err, "");
	assert_eq!(outcome.flow(), &ControlFlow::Continue(()));
}

#[test]
fn a_match_left_undeclared_is_declined() {
	let outcome = settled(Ok(false), Ok(true), Ok(()), "y");

	assert_eq!(outcome.log, ["run", "decline"]);
	assert_eq!(outcome.err, "");
}

#[test]
fn a_failed_match_is_told_on_err_then_declared_by_hand() {
	let outcome = settled(Err("no link"), Ok(true), Ok(()), "y");

	assert_eq!(outcome.log, ["run", "declare"]);
	assert!(outcome.err.contains("no link"), "{}", outcome.err);
	assert!(!outcome.out.contains("no link"), "{}", outcome.out);
}

#[test]
fn a_failed_match_declared_by_hand_as_declined_is_declined() {
	let outcome = settled(Err("no link"), Ok(false), Ok(()), "y");

	assert_eq!(outcome.log, ["run", "declare", "decline"]);
}

#[test]
fn the_recommendation_is_shown_before_the_prompt_on_out() {
	let outcome = settled(Ok(true), Ok(true), Ok(()), "y");

	assert!(
		outcome.out.starts_with("\n3 collaborative-filtering 4\n"),
		"{}",
		outcome.out
	);
	assert!(outcome.out.ends_with("0.500\n\n"), "{}", outcome.out);
}

#[test]
fn a_no_at_the_prompt_stops_the_run() {
	let outcome = settled(Ok(true), Ok(true), Ok(()), "n");

	assert_eq!(outcome.flow(), &ControlFlow::Break(()));
}

#[test]
fn a_declaration_that_fails_stops_before_declining_or_asking() {
	let outcome = settled(Err("no link"), Err("cannot declare"), Ok(()), "y");

	assert_eq!(outcome.log, ["run", "declare"]);
	assert_eq!(outcome.out.matches('\n').count(), 3);
	assert_eq!(outcome.error(), "cannot declare");
}

#[test]
fn a_decline_that_fails_stops_before_asking() {
	let outcome = settled(Ok(false), Ok(true), Err("cannot decline"), "y");

	assert_eq!(outcome.log, ["run", "decline"]);
	assert!(!outcome.out.ends_with("\n\n"), "{}", outcome.out);
	assert_eq!(outcome.error(), "cannot decline");
}

fn refused(out_refuses: bool, run: Result<bool, &'static str>) -> (Vec<&'static str>, String) {
	let mut sink = Refusing;
	let mut other: Vec<u8> = Vec::new();

	let driven = if out_refuses {
		drive(&mut sink, &mut other, run, Ok(true), Ok(()), "y")
	} else {
		drive(&mut other, &mut sink, run, Ok(true), Ok(()), "y")
	};

	(
		driven.log,
		driven.result.expect_err("a refusing writer").to_string(),
	)
}

#[test]
fn an_out_that_refuses_fails_before_the_match_runs() {
	assert_eq!(refused(true, Ok(true)), (Vec::new(), "refused".to_owned()));
}

#[test]
fn an_err_that_refuses_fails_before_the_declaration() {
	assert_eq!(
		refused(false, Err("no link")),
		(vec!["run"], "refused".to_owned())
	);
}
