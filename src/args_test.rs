use clap::{Parser, error::ErrorKind};

use crate::args::Args;

fn parsed(arg: &[&str]) -> Result<Args, clap::Error> {
	Args::try_parse_from(["declarative_listen", "recommend"].iter().chain(arg))
}

fn refused(arg: &[&str]) -> Option<ErrorKind> {
	parsed(arg).err().map(|error| error.kind())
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
	assert!(parsed(&["--json", "--limit", "3"]).is_ok());
}

#[test]
fn json_takes_every_island_arg() {
	assert!(parsed(&["--json", "--source", "island", "--genre", "touhou"]).is_ok());
}
