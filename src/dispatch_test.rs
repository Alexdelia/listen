use std::{env, fs, iter::once, path::PathBuf};

use clap::Parser as _;

use crate::{args::Args, dispatch::start, test_support::Scratch, world::test_support::in_memory};

const MISSING: &str = "/nonexistent/declarative_listen/listen.ron";

fn working_in(scratch: &Scratch) {
	env::set_current_dir(scratch.path()).unwrap();
}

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
	let scratch = Scratch::new("dispatch_backtest");
	working_in(&scratch);
	let (mut world, _heard) = in_memory();

	let error = start(args_of(&["recommend", "--backtest"]), &mut world).unwrap_err();

	assert_eq!(
		error.to_string(),
		"--backtest needs source forecast, not all"
	);
}

#[test]
fn sync_without_a_dotenv_file_stops_before_reading_the_declaration() {
	let scratch = Scratch::new("dispatch_sync_no_dotenv");
	working_in(&scratch);
	let (mut world, _heard) = in_memory();

	let error = start(args_of(&[MISSING]), &mut world).unwrap_err();

	assert_eq!(error.to_string(), ".env: path not found");
}

#[test]
fn sync_with_a_dotenv_file_stops_on_its_first_read_of_the_declaration() {
	let scratch = Scratch::new("dispatch_sync_dotenv");
	fs::write(scratch.path().join(".env"), "").unwrap();
	working_in(&scratch);
	let (mut world, _heard) = in_memory();

	let error = start(args_of(&[MISSING]), &mut world).unwrap_err();

	assert_eq!(error.to_string(), format!("cannot read {MISSING}"));
}

#[test]
fn recommend_stops_on_its_first_read_of_the_declaration() {
	let scratch = Scratch::new("dispatch_recommend");
	working_in(&scratch);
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
	let scratch = Scratch::new("dispatch_refresh");
	working_in(&scratch);
	let (mut world, heard) = in_memory();

	let error = start(args_of(&["--refresh-metadata", MISSING]), &mut world).unwrap_err();

	assert!(error.to_string().starts_with("cannot run rsgain"));
	assert_eq!(heard.out.text(), "");
	assert_eq!(heard.err.text(), "");
}

#[test]
fn match_stops_on_its_fetch_from_a_musicbrainz_nothing_answers() {
	let scratch = Scratch::new("dispatch_match");
	working_in(&scratch);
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
