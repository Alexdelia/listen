use chrono::NaiveDate;
use console::strip_ansi_codes;

use crate::{
	declaration::Source,
	recommend::{
		consider::{
			render::render,
			test_support::{NOW, clock_at, reading},
		},
		recommendation::{Origin, Recommendation},
	},
};

fn recommendation(origin: Origin) -> Recommendation {
	Recommendation {
		mbid: Source::from_bytes([7; 16]),
		origin,
	}
}

fn collaborative_filtering(score: f32) -> Origin {
	Origin::CollaborativeFiltering {
		latest_listened_at: None,
		position: 0,
		score,
	}
}

#[test]
fn the_index_the_source_and_its_position_sit_above_the_mbid() {
	let shown = render(
		3,
		recommendation(Origin::WeeklyExploration {
			position: 5,
			week: NaiveDate::from_ymd_opt(2026, 7, 12).unwrap_or_default(),
		}),
		&reading(&clock_at(NOW)),
	);
	let mut line = shown.lines();
	let head = line.next().unwrap_or_default();

	assert!(head.contains('3'), "{head}");
	assert!(head.contains("weekly-exploration"), "{head}");
	assert!(head.contains("2026-07-12"), "{head}");
	assert!(strip_ansi_codes(head).ends_with('5'), "{head}");

	let body = line.next().unwrap_or_default();

	assert!(
		strip_ansi_codes(body)
			.contains("https://musicbrainz.org/recording/07070707-0707-0707-0707-070707070707"),
		"{body}"
	);
	assert_eq!(line.next(), None);
}

#[test]
fn a_collaborative_filtering_score_stays_on_the_mbid_line() {
	let shown = render(
		0,
		recommendation(collaborative_filtering(0.5)),
		&reading(&clock_at(NOW)),
	);
	let mut line = shown.lines();

	assert!(!line.next().unwrap_or_default().contains("0.500"));
	assert!(line.next().unwrap_or_default().contains("0.500"));
}
