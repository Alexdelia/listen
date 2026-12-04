use console::strip_ansi_codes;

use crate::{
	declaration::Source,
	outlier::{
		render::render,
		test_support::{Ground, analysis, record, tagged, undeclared},
	},
	world::test_support::RefusingOn,
};

#[test]
fn the_report_is_the_matched_count_the_medians_the_outliers_then_the_undeclared_listens() {
	let ground = Ground::new("report_whole");
	let mbid = Source::from_u128(1);
	tagged(
		ground.recording(),
		mbid,
		"Fairy Dance",
		"UNDEAD CORPORATION",
	);
	let (mut out, mut err) = (Vec::new(), Vec::new());

	render(
		&mut out,
		&mut err,
		&analysis(vec![record(mbid)], undeclared(1)),
		&ground.place(),
		"rob",
	)
	.unwrap();

	let shown = strip_ansi_codes(&String::from_utf8(out).unwrap()).into_owned();
	let position = |part: &str| {
		shown
			.find(part)
			.unwrap_or_else(|| panic!("{part} in {shown}"))
	};
	assert!(position("matched 3/5") < position("median listen/day"));
	assert!(position("median listen/day") < position("1 outlier"));
	assert!(position("1 outlier") < position("4->2   3/10"));
	assert!(position("4->2   3/10") < position("1 listen not in file"));
	assert!(
		shown.contains("Fairy Dance - UNDEAD CORPORATION\n\n1 listen"),
		"{shown}"
	);
	assert_eq!(err, b"");
}

#[test]
fn no_outlier_says_none() {
	let ground = Ground::new("report_none");
	let (mut out, mut err) = (Vec::new(), Vec::new());

	render(
		&mut out,
		&mut err,
		&analysis(Vec::new(), Vec::new()),
		&ground.place(),
		"rob",
	)
	.unwrap();

	let shown = strip_ansi_codes(&String::from_utf8(out).unwrap()).into_owned();
	assert!(shown.contains("\n0 outlier\nnone\n"), "{shown}");
}

#[test]
fn an_out_that_refuses_stops_the_report_at_the_part_it_refuses() {
	let ground = Ground::new("report_refused");
	let mbid = Source::from_u128(1);

	for refused in ["matched", "median", "outlier", "none", "->", "not in file"] {
		let given = if refused == "none" {
			analysis(Vec::new(), Vec::new())
		} else {
			analysis(vec![record(mbid)], undeclared(1))
		};

		let error = render(
			&mut RefusingOn(refused),
			&mut Vec::new(),
			&given,
			&ground.place(),
			"rob",
		)
		.unwrap_err();

		assert_eq!(error.to_string(), "refused", "{refused}");
	}
}
