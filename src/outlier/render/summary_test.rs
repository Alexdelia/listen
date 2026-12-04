use console::strip_ansi_codes;

use crate::{
	outlier::{
		render::{matched, median},
		test_support::analysis,
	},
	world::test_support::{Refusing, RefusingOn},
};

fn plain(out: Vec<u8>) -> String {
	strip_ansi_codes(&String::from_utf8(out).unwrap()).into_owned()
}

#[test]
fn the_matched_count_is_told_against_the_declared_one() {
	let mut out = Vec::new();

	matched(&mut out, &analysis(Vec::new(), Vec::new())).unwrap();

	assert_eq!(plain(out), "matched 3/5 declared recording\n");
}

#[test]
fn the_median_of_each_q_is_told_with_how_many_entries_hold_it() {
	let mut out = Vec::new();

	median(&mut out, &analysis(Vec::new(), Vec::new())).unwrap();

	assert_eq!(
		plain(out),
		"\nmedian listen/day per q (declared)\n\
		q1: 0.1000    2 40%\n\
		q4: 1.0000    3 60%\n"
	);
}

#[test]
fn a_q_without_a_median_is_told_with_its_count_alone() {
	let mut out = Vec::new();
	let mut report = analysis(Vec::new(), Vec::new());
	report.median.clear();

	median(&mut out, &report).unwrap();

	assert!(plain(out).ends_with("q4:    3 60%\n"));
}

#[test]
fn no_declared_entry_divides_the_percent_by_one_not_by_zero() {
	let mut out = Vec::new();
	let mut report = analysis(Vec::new(), Vec::new());
	report.declared = 0;

	median(&mut out, &report).unwrap();

	assert!(plain(out).contains("q4: 1.0000    3300%\n"));
}

#[test]
fn an_out_that_refuses_stops_a_median_line() {
	let error = median(&mut RefusingOn("q4:"), &analysis(Vec::new(), Vec::new())).unwrap_err();

	assert_eq!(error.to_string(), "refused");
}

#[test]
fn an_out_that_refuses_stops_the_matched_count() {
	let error = matched(&mut Refusing, &analysis(Vec::new(), Vec::new())).unwrap_err();

	assert_eq!(error.to_string(), "refused");
}

#[test]
fn an_out_that_refuses_stops_the_median_headline() {
	let error = median(&mut Refusing, &analysis(Vec::new(), Vec::new())).unwrap_err();

	assert_eq!(error.to_string(), "refused");
}
