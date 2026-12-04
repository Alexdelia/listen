use console::strip_ansi_codes;

use crate::{args::RecommendSort, recommend::listen_count::Report, world::test_support::Refusing};

fn report() -> Report {
	Report {
		artist: "Mili".to_owned(),
		sort: RecommendSort::Popularity,
		recording: 20,
		dated: 17,
		ranked: 14,
	}
}

#[test]
fn the_header_is_printed_on_its_own_line() {
	let mut out = Vec::new();

	report().print(&mut out).expect("a writer that takes it");

	assert_eq!(
		strip_ansi_codes(&String::from_utf8(out).expect("utf8")),
		"Mili 14 listened of 20 recording\n"
	);
}

#[test]
fn a_writer_that_refuses_fails_the_print() {
	assert!(report().print(&mut Refusing).is_err());
}
