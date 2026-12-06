use std::fs;

use console::strip_ansi_codes;

use crate::{
	outlier::{
		render::{
			listing::listed,
			undeclared::{CAP, more, undeclared},
		},
		test_support::undeclared as undeclared_of,
	},
	test_support::Scratch,
	world::test_support::{Refusing, RefusingOn},
};

fn plain(text: Vec<u8>) -> String {
	strip_ansi_codes(&String::from_utf8(text).unwrap()).into_owned()
}

#[test]
fn the_cap_holds_back_what_is_printed_not_what_is_written() {
	assert_eq!(more(&undeclared_of(CAP)), 0);
	assert_eq!(more(&undeclared_of(CAP + 3)), 3);
	assert_eq!(
		listed(&undeclared_of(CAP))
			.unwrap_or_default()
			.lines()
			.count(),
		CAP + 1
	);
}

#[test]
fn the_listens_not_in_the_file_are_told_one_per_line_and_kept_in_the_cache() {
	let scratch = Scratch::new("render_undeclared_few");
	let (mut out, mut err) = (Vec::new(), Vec::new());
	let list = undeclared_of(2);

	undeclared(&mut out, &mut err, scratch.path(), &list, "rob").unwrap();

	assert_eq!(
		plain(out),
		format!(
			"\n2 listen not in file\n   9 {} Fairy Dance - UNDEAD CORPORATION\n   9 {} Fairy Dance - UNDEAD CORPORATION\n",
			list[0].mbid, list[1].mbid
		)
	);
	assert_eq!(err, b"");
	assert_eq!(
		fs::read_to_string(scratch.path().join("undeclared").join("rob.csv")).unwrap(),
		listed(&list).unwrap()
	);
}

#[test]
fn nothing_undeclared_says_none() {
	let scratch = Scratch::new("render_undeclared_none");
	let (mut out, mut err) = (Vec::new(), Vec::new());

	undeclared(&mut out, &mut err, scratch.path(), &[], "rob").unwrap();

	assert_eq!(plain(out), "\n0 listen not in file\nnone\n");
}

#[test]
fn what_the_cap_holds_back_is_counted_and_the_file_it_was_kept_in_is_named() {
	let scratch = Scratch::new("render_undeclared_capped");
	let (mut out, mut err) = (Vec::new(), Vec::new());

	undeclared(
		&mut out,
		&mut err,
		scratch.path(),
		&undeclared_of(CAP + 7),
		"rob",
	)
	.unwrap();

	let shown = plain(out);
	assert_eq!(shown.lines().count(), 2 + CAP + 2);
	assert!(shown.contains("\n+7 more\n"), "{shown}");
	assert!(shown.ends_with(&format!(
		"{}\n",
		scratch.path().join("undeclared").join("rob.csv").display()
	)));
}

#[test]
fn a_cache_that_cannot_be_written_is_told_on_err_and_the_report_goes_on() {
	let scratch = Scratch::new("render_undeclared_unwritable");
	fs::create_dir_all(scratch.path().join("undeclared").join("rob.csv")).unwrap();
	let (mut out, mut err) = (Vec::new(), Vec::new());

	undeclared(&mut out, &mut err, scratch.path(), &undeclared_of(1), "rob").unwrap();

	assert!(plain(out).starts_with("\n1 listen not in file\n"));
	let told = String::from_utf8(err).unwrap();
	assert!(told.contains("cannot write"), "{told}");
	assert!(told.contains("Is a directory"), "{told}");
}

#[test]
fn an_err_that_refuses_stops_the_report_of_a_cache_that_cannot_be_written() {
	let scratch = Scratch::new("render_undeclared_err_refused");
	fs::create_dir_all(scratch.path().join("undeclared").join("rob.csv")).unwrap();
	let mut out = Vec::new();

	let error = undeclared(
		&mut out,
		&mut Refusing,
		scratch.path(),
		&undeclared_of(1),
		"rob",
	)
	.unwrap_err();

	assert_eq!(error.to_string(), "refused");
}

#[test]
fn an_out_that_refuses_stops_each_part_of_the_report() {
	let scratch = Scratch::new("render_undeclared_out_refused");
	let list = undeclared_of(CAP + 1);

	for refused in ["listen not in file", "Fairy Dance", "more", "rob.csv"] {
		let error = undeclared(
			&mut RefusingOn(refused),
			&mut Vec::new(),
			scratch.path(),
			&list,
			"rob",
		)
		.unwrap_err();

		assert_eq!(error.to_string(), "refused", "{refused}");
	}
}

#[test]
fn an_out_that_refuses_stops_the_none() {
	let scratch = Scratch::new("render_undeclared_none_refused");

	let error = undeclared(
		&mut RefusingOn("none"),
		&mut Vec::new(),
		scratch.path(),
		&[],
		"rob",
	)
	.unwrap_err();

	assert_eq!(error.to_string(), "refused");
}
