use chrono::{DateTime, Months, NaiveDate, Utc};
use console::strip_ansi_codes;

use crate::{
	declaration::Source,
	recommend::{
		consider::render::{label, near_line, render},
		recommendation::{Origin, Recommendation},
	},
};

fn collaborative_filtering(score: f32, latest_listened_at: Option<DateTime<Utc>>) -> Origin {
	Origin::CollaborativeFiltering {
		position: 0,
		score,
		latest_listened_at,
	}
}

fn recommendation(origin: Origin) -> Recommendation {
	Recommendation {
		mbid: Source::from_bytes([7; 16]),
		origin,
	}
}

#[test]
fn the_index_the_source_and_its_position_sit_above_the_mbid() {
	let shown = render(
		3,
		&recommendation(Origin::WeeklyExploration {
			week: NaiveDate::from_ymd_opt(2026, 7, 12).unwrap_or_default(),
			position: 5,
		}),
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
	let shown = render(0, &recommendation(collaborative_filtering(0.5, None)));
	let mut line = shown.lines();

	assert!(!line.next().unwrap_or_default().contains("0.500"));
	assert!(line.next().unwrap_or_default().contains("0.500"));
}

#[test]
fn collaborative_filtering_shows_the_score() {
	let shown = label(&collaborative_filtering(0.432_1, None));

	assert!(shown.contains("0.432"), "{shown}");
}

#[test]
fn an_island_recommendation_shows_its_play_before_its_listener_before_its_backer() {
	let shown = label(&Origin::Island {
		name: "touhou / speedcore".to_string(),
		member: 30,
		score: 1993.2,
		backer: 51,
		listener: 671,
		plays: 7083,
		position: 0,
		stay: true,
	});

	let at = |of: &str| {
		shown
			.find(of)
			.unwrap_or_else(|| unreachable!("{of} not shown in {shown}"))
	};

	let play = at("7083");
	let listener = at("671");
	let backer = at("51");

	assert!(play < listener && listener < backer, "{shown}");
	assert!(shown.contains("1993.200"), "{shown}");
}

#[test]
fn a_recent_listen_shows_date_and_time() {
	let at = Utc::now();
	let shown = label(&collaborative_filtering(1.0, Some(at)));

	assert!(
		shown.contains(&at.format("%Y-%m-%d %H:%M").to_string()),
		"{shown}"
	);
}

#[test]
fn an_old_listen_shows_only_the_date() {
	let at = Utc::now()
		.checked_sub_months(Months::new(2))
		.unwrap_or_default();
	let shown = label(&collaborative_filtering(1.0, Some(at)));

	assert!(
		shown.contains(&at.format("%Y-%m-%d").to_string()),
		"{shown}"
	);
	assert!(!shown.contains(&at.format("%H:%M").to_string()), "{shown}");
}

fn listen_count(released: Option<NaiveDate>) -> Origin {
	Origin::ListenCount {
		listen: 1_259_231,
		user: 85_027,
		released,
		position: 0,
	}
}

#[test]
fn a_listen_count_recommendation_shows_its_listen_and_user_count() {
	let shown = strip_ansi_codes(&label(&listen_count(None))).into_owned();

	assert!(shown.contains("1259231 listen"), "{shown}");
	assert!(shown.contains("85027 user"), "{shown}");
}

#[test]
fn a_dated_listen_count_recommendation_shows_its_release_date() {
	let shown =
		strip_ansi_codes(&label(&listen_count(NaiveDate::from_ymd_opt(2010, 5, 24)))).into_owned();

	assert!(shown.contains("2010-05-24"), "{shown}");
}

#[test]
fn an_undated_listen_count_recommendation_ends_on_its_user_count() {
	let shown = strip_ansi_codes(&label(&listen_count(None))).into_owned();

	assert!(shown.ends_with("85027 user"), "{shown}");
}

#[test]
fn a_weekly_recommendation_adds_nothing_to_the_mbid() {
	let shown = label(&Origin::WeeklyExploration {
		week: NaiveDate::from_ymd_opt(2026, 7, 12).unwrap_or_default(),
		position: 3,
	});

	assert!(shown.is_empty(), "{shown}");
}

fn forecast() -> Origin {
	Origin::Forecast {
		expected: 61.4,
		raw: 57.2,
		support: 23,
		near: Vec::new(),
		position: 0,
		worth: 61.4,
		redundancy: 0.0,
	}
}

#[test]
fn a_forecast_recommendation_shows_its_expected_rating_raw_and_support() {
	let shown = label(&forecast());

	assert!(shown.contains("61"), "{shown}");
	assert!(shown.contains("raw 57"), "{shown}");
	assert!(shown.contains("23"), "{shown}");
	assert_eq!(shown.lines().count(), 1, "{shown}");
}

#[test]
fn a_forecast_recommendation_lists_what_it_is_near_with_their_q() {
	let near = near_line(&[
		("Mela! - 緑黄色社会".to_string(), 3),
		("POP/STARS - K/DA".to_string(), 0),
	]);

	assert!(near.contains("Mela!") && near.contains("q3"), "{near}");
	assert!(near.contains("POP/STARS") && near.contains("q0"), "{near}");
}
