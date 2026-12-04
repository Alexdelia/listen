use console::strip_ansi_codes;

use crate::{
	recommend::forecast::{backtest::print, calibrate::Calibration},
	world::test_support::Refusing,
};

const POINT: [(u8, f32); 5] = [(0, 10.0), (1, 20.0), (2, 30.0), (3, 40.0), (4, 50.0)];

fn printed(calibration: Calibration) -> Vec<String> {
	let mut out = Vec::new();

	print(&POINT, calibration, &mut out).unwrap();

	strip_ansi_codes(&String::from_utf8(out).unwrap())
		.lines()
		.map(str::to_owned)
		.collect()
}

#[test]
fn the_backtest_opens_with_how_many_picks_it_rates_and_how_they_rank() {
	let line = printed(Calibration::Uncalibrated { rated: 5 });

	assert_eq!(
		line.first().map(String::as_str),
		Some("5 rated picks  spearman 1.00  uncalibrated, 5 rated picks")
	);
	assert_eq!(
		line.get(1).map(String::as_str),
		Some("band    n  raw  expected  actual   q0  q2+")
	);
}

#[test]
fn the_backtest_prints_one_row_per_band_with_the_expected_rating() {
	let line = printed(Calibration::Fitted {
		intercept: 5.0,
		slope: 2.0,
		rated: 5,
	});

	assert_eq!(line.len(), 7);
	assert_eq!(
		line.get(2).map(String::as_str),
		Some("   1    1   10        25       5  100%   0%")
	);
	assert_eq!(
		line.get(6).map(String::as_str),
		Some("   5    1   50       105     100    0% 100%")
	);
}

#[test]
fn a_backtest_without_a_rated_pick_prints_only_its_two_header_lines() {
	let mut out = Vec::new();

	print(&[], Calibration::Uncalibrated { rated: 0 }, &mut out).unwrap();

	assert_eq!(String::from_utf8(out).unwrap().lines().count(), 2);
}

#[test]
fn a_writer_that_refuses_fails_the_backtest() {
	assert!(
		print(
			&POINT,
			Calibration::Uncalibrated { rated: 5 },
			&mut Refusing
		)
		.is_err()
	);
}
