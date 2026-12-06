use std::{iter::once, path::PathBuf};

use clap::Parser as _;

use crate::{args::Args, dispatch::start, world::test_support::in_memory};

const MISSING: &str = "/nonexistent/declarative_listen/listen.ron";

fn args_of(arg: &[&str]) -> Args {
	Args::try_parse_from(once("declarative_listen").chain(arg.iter().copied())).unwrap()
}

#[test]
fn completion_writes_its_script_to_out() {
	let (mut world, heard) = in_memory();

	start(args_of(&["completion", "zsh"]), &mut world).unwrap();

	assert!(heard.out.text().starts_with("#compdef declarative_listen"));
}

#[test]
fn completion_defaults_to_bash() {
	let (mut world, heard) = in_memory();

	start(args_of(&["completion"]), &mut world).unwrap();

	assert!(heard.out.text().starts_with("_declarative_listen() {"));
}

#[test]
fn recommend_refuses_a_backtest_off_the_forecast_source_before_anything_runs() {
	let (mut world, _heard) = in_memory();

	let error = start(args_of(&["recommend", "--backtest"]), &mut world).unwrap_err();

	assert_eq!(
		error.to_string(),
		"--backtest needs source forecast, not all"
	);
}

#[test]
fn sync_stops_on_its_first_read() {
	let (mut world, _heard) = in_memory();

	let error = start(args_of(&[MISSING]), &mut world).unwrap_err();

	let message = error.to_string();
	let first_read = [String::from(".env: "), format!("cannot read {MISSING}")];
	assert!(
		first_read
			.iter()
			.any(|start| message.starts_with(start.as_str())),
		"{message}"
	);
}

#[test]
fn recommend_stops_on_its_first_read_of_the_declaration() {
	let (mut world, heard) = in_memory();
	let mut args = args_of(&["recommend", "--source", "island"]);
	args.path = PathBuf::from(MISSING);

	let error = start(args, &mut world).unwrap_err();

	assert_eq!(error.to_string(), format!("cannot read {MISSING}"));
	assert_eq!(heard.out.text(), "");
	assert_eq!(heard.err.text(), "");
}

#[test]
fn sync_refreshing_metadata_stops_without_rsgain_before_reading_the_declaration() {
	let (mut world, heard) = in_memory();

	let error = start(args_of(&["--refresh-metadata", MISSING]), &mut world).unwrap_err();

	assert!(error.to_string().starts_with("cannot run rsgain"));
	assert_eq!(heard.out.text(), "");
	assert_eq!(heard.err.text(), "");
}

#[test]
fn match_stops_on_its_fetch_from_a_musicbrainz_nothing_answers() {
	let (mut world, heard) = in_memory();

	let error = start(
		args_of(&["match", "6a04afe4-cf2f-4052-a1e5-b6eea14eaefd"]),
		&mut world,
	)
	.unwrap_err();

	assert!(
		error
			.to_string()
			.starts_with("failed to fetch recording 6a04afe4-cf2f-4052-a1e5-b6eea14eaefd\n")
	);
	assert_eq!(heard.out.text(), "");
}
