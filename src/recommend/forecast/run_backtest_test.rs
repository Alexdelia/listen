use std::fs;

use crate::{
	declaration::Quality,
	recommend::forecast::{
		run_backtest::backtest,
		test_support::{LOVED, db, fans, local},
	},
	test_support::Scratch,
	world::test_support::Refusing,
};

const LIKED_SEED: u32 = 0;
const NEAR_LIKED: u32 = 1;

const DECLARED: [(u32, Quality); 1] = [(LIKED_SEED, 3)];

fn listen() -> Vec<(u32, u32, u16)> {
	[fans(0..5, LIKED_SEED, LOVED), fans(0..5, NEAR_LIKED, LOVED)].concat()
}

#[test]
fn a_backtest_without_a_forecast_log_rates_no_pick() {
	let scratch = Scratch::new("backtest_unlogged");
	let island = scratch.path().join("island.jsonl");
	let local = local(db(&listen(), &DECLARED, &[]), &DECLARED);
	let mut out = Vec::new();

	backtest(&local, &island, scratch.path(), &mut out).unwrap();

	let text = console::strip_ansi_codes(&String::from_utf8(out).unwrap()).into_owned();
	assert!(
		text.starts_with("0 rated picks  spearman 0.00  uncalibrated, 0 rated picks\n"),
		"{text}"
	);
}

#[test]
fn a_backtest_on_an_index_without_its_tables_fails() {
	let scratch = Scratch::new("backtest_bare");
	let island = scratch.path().join("island.jsonl");
	let local = local(duckdb::Connection::open_in_memory().unwrap(), &DECLARED);

	assert!(backtest(&local, &island, scratch.path(), &mut Vec::new()).is_err());
}

#[test]
fn a_backtest_whose_forecast_log_cannot_be_read_fails() {
	let scratch = Scratch::new("backtest_unreadable");
	let island = scratch.path().join("island.jsonl");
	fs::create_dir_all(scratch.path().join("forecast.jsonl")).unwrap();
	let local = local(db(&listen(), &DECLARED, &[]), &DECLARED);

	assert!(backtest(&local, &island, scratch.path(), &mut Vec::new()).is_err());
}

#[test]
fn a_backtest_on_a_writer_that_refuses_fails() {
	let scratch = Scratch::new("backtest_refused");
	let island = scratch.path().join("island.jsonl");
	let local = local(db(&listen(), &DECLARED, &[]), &DECLARED);

	assert!(backtest(&local, &island, scratch.path(), &mut Refusing).is_err());
}
