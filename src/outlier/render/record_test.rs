use console::strip_ansi_codes;

use crate::{
	declaration::Source,
	outlier::{
		render::{line, outlier_header, record::rendered},
		test_support::{record, tagged},
	},
	test_support::Scratch,
	world::test_support::Refusing,
};

#[test]
fn a_line_is_labelled_by_the_recording_found_in_the_given_directory() {
	let scratch = Scratch::new("render_labelled");
	let mbid = Source::from_u128(1);
	tagged(scratch.path(), mbid, "Fairy Dance", "UNDEAD CORPORATION");

	let line = strip_ansi_codes(&rendered(&record(mbid), scratch.path())).into_owned();

	assert!(line.ends_with("Fairy Dance - UNDEAD CORPORATION"), "{line}");
}

#[test]
fn a_line_whose_recording_is_not_in_the_given_directory_carries_no_label() {
	let scratch = Scratch::new("render_unlabelled");
	let mbid = Source::from_u128(2);

	let line = strip_ansi_codes(&rendered(&record(mbid), scratch.path())).into_owned();

	assert!(line.ends_with(&format!("{mbid} ")), "{line}");
}

#[test]
fn a_line_tells_declared_observed_listen_days_and_rate() {
	let scratch = Scratch::new("render_columns");
	let mbid = Source::from_u128(3);

	let line = strip_ansi_codes(&rendered(&record(mbid), scratch.path())).into_owned();

	assert_eq!(line, format!("4->2   3/10   0.3000 {mbid} "));
}

#[test]
fn an_entry_never_listened_to_reads_the_same_columns_as_one_that_was() {
	let scratch = Scratch::new("render_never");
	let mut never = record(Source::from_u128(4));
	never.listen = 0;
	never.observed = 5;

	let line = strip_ansi_codes(&rendered(&never, scratch.path())).into_owned();

	assert!(line.starts_with("4->5   0/10  "), "{line}");
}

#[test]
fn a_line_is_written_to_out_followed_by_a_newline() {
	let scratch = Scratch::new("render_line");
	let mbid = Source::from_u128(5);
	let mut out = Vec::new();

	line(&mut out, &record(mbid), scratch.path()).unwrap();

	assert_eq!(
		strip_ansi_codes(&String::from_utf8(out).unwrap()),
		format!("4->2   3/10   0.3000 {mbid} \n")
	);
}

#[test]
fn the_outlier_count_heads_the_list() {
	let mut out = Vec::new();

	outlier_header(&mut out, 2).unwrap();

	assert_eq!(
		strip_ansi_codes(&String::from_utf8(out).unwrap()),
		"\n2 outlier\n"
	);
}

#[test]
fn an_out_that_refuses_stops_a_line() {
	let scratch = Scratch::new("render_line_refused");

	let error = line(&mut Refusing, &record(Source::from_u128(6)), scratch.path()).unwrap_err();

	assert_eq!(error.to_string(), "refused");
}

#[test]
fn an_out_that_refuses_stops_the_outlier_headline() {
	let error = outlier_header(&mut Refusing, 1).unwrap_err();

	assert_eq!(error.to_string(), "refused");
}
