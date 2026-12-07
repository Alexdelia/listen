use console::strip_ansi_codes;

use crate::{
	declaration::Source,
	recommend::{
		consider::{
			show::show,
			test_support::{NOW, clock_at, reading},
		},
		recommendation::{Origin, Recommendation},
	},
	world::test_support::Refusing,
};

fn recommendation() -> Recommendation {
	Recommendation {
		mbid: Source::from_bytes([7; 16]),
		origin: Origin::CollaborativeFiltering {
			latest_listened_at: None,
			position: 4,
			score: 0.5,
		},
	}
}

#[test]
fn a_blank_line_then_the_recommendation_is_printed() {
	let mut out = Vec::new();

	show(&mut out, 3, recommendation(), &reading(&clock_at(NOW))).expect("a writer that takes it");

	let text = strip_ansi_codes(&String::from_utf8(out).expect("utf8")).into_owned();
	assert!(
		text.starts_with("\n3 collaborative-filtering 4\n"),
		"{text}"
	);
	assert!(
		text.ends_with(
			"https://musicbrainz.org/recording/07070707-0707-0707-0707-070707070707 0.500\n"
		),
		"{text}"
	);
}

#[test]
fn a_writer_that_refuses_fails_the_show() {
	assert!(show(&mut Refusing, 3, recommendation(), &reading(&clock_at(NOW))).is_err());
}
