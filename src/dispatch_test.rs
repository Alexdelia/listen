use std::iter::once;

use clap::Parser as _;

use crate::{args::Args, dispatch::start, world::test_support::in_memory};

const MISSING: &str = "/nonexistent/declarative_listen/listen.ron";

fn args_of(arg: &[&str]) -> Args {
	Args::try_parse_from(once("declarative_listen").chain(arg.iter().copied())).unwrap()
}

#[test]
fn completion_writes_its_script_to_out() {
	let (mut world, sink) = in_memory();

	start(args_of(&["completion", "zsh"]), &mut world).unwrap();

	assert!(sink.text().starts_with("#compdef declarative_listen"));
}

#[test]
fn completion_defaults_to_bash() {
	let (mut world, sink) = in_memory();

	start(args_of(&["completion"]), &mut world).unwrap();

	assert!(sink.text().starts_with("_declarative_listen() {"));
}

#[test]
fn recommend_refuses_a_backtest_off_the_forecast_source_before_anything_runs() {
	let (mut world, _sink) = in_memory();

	let error = start(args_of(&["recommend", "--backtest"]), &mut world).unwrap_err();

	assert_eq!(
		error.to_string(),
		"--backtest needs source forecast, not all"
	);
}

#[test]
fn sync_stops_on_its_first_read() {
	let (mut world, _sink) = in_memory();

	let error = start(args_of(&[MISSING]), &mut world).unwrap_err();

	let message = error.to_string();
	assert!(
		message.starts_with(".env: ") || message == format!("cannot read {MISSING}"),
		"{message}"
	);
}
