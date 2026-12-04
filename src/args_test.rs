use std::iter::once;

use clap::{CommandFactory as _, Parser as _, error::ErrorKind};

use crate::args::Args;

const HELP_COMMAND_LINE: &str = include_str!("args_test/help/command_line.txt");
const HELP_COMPLETION: &str = include_str!("args_test/help/completion.txt");
const HELP_MATCH: &str = include_str!("args_test/help/match.txt");
const HELP_OUTLIER: &str = include_str!("args_test/help/outlier.txt");
const HELP_RECOMMEND: &str = include_str!("args_test/help/recommend.txt");

fn parsed(arg: &[&str]) -> Result<Args, clap::Error> {
	Args::try_parse_from(["declarative_listen", "recommend"].iter().chain(arg))
}

fn refused(arg: &[&str]) -> Option<ErrorKind> {
	parsed(arg).err().map(|error| error.kind())
}

fn limit_of(arg: &[&str]) -> Option<usize> {
	Args::command()
		.try_get_matches_from(
			once("declarative_listen")
				.chain(once("recommend"))
				.chain(arg.iter().copied()),
		)
		.unwrap()
		.subcommand_matches("recommend")
		.and_then(|matches| matches.get_one::<usize>("limit").copied())
}

fn help_of(arg: &[&str]) -> String {
	let error = Args::try_parse_from(once("declarative_listen").chain(arg.iter().copied()))
		.err()
		.unwrap();

	assert_eq!(error.kind(), ErrorKind::DisplayHelp);

	error.to_string()
}

#[test]
fn json_refuses_ask() {
	assert_eq!(
		refused(&["--json", "--ask"]),
		Some(ErrorKind::ArgumentConflict)
	);
}

#[test]
fn json_refuses_backtest() {
	assert_eq!(
		refused(&["--json", "--backtest", "--source", "forecast"]),
		Some(ErrorKind::ArgumentConflict)
	);
}

#[test]
fn limit_needs_json() {
	assert_eq!(
		refused(&["--limit", "3"]),
		Some(ErrorKind::MissingRequiredArgument)
	);
	assert_eq!(limit_of(&["--json", "--limit", "3"]), Some(3));
}

#[test]
fn json_takes_every_island_arg() {
	assert_eq!(
		limit_of(&["--json", "--source", "island", "--genre", "touhou"]),
		Some(50)
	);
}

#[test]
fn command_line_help_is_unchanged() {
	assert_eq!(help_of(&["--help"]), HELP_COMMAND_LINE);
}

#[test]
fn completion_help_is_unchanged() {
	assert_eq!(help_of(&["completion", "--help"]), HELP_COMPLETION);
}

#[test]
fn match_help_is_unchanged() {
	assert_eq!(help_of(&["match", "--help"]), HELP_MATCH);
}

#[test]
fn outlier_help_is_unchanged() {
	assert_eq!(help_of(&["outlier", "--help"]), HELP_OUTLIER);
}

#[test]
fn recommend_help_is_unchanged() {
	assert_eq!(help_of(&["recommend", "--help"]), HELP_RECOMMEND);
}
