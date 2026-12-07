use console::strip_ansi_codes;
use jiff::{Timestamp, civil::Date};
use listen_clock::{
	Clock as _,
	test_support::{Manual, before_jiff_range},
};
use std::time::Duration;

use crate::{
	declaration::Source,
	recommend::{
		consider::{
			label::label,
			reader::Reader,
			test_support::{NOW, clock_at, reading},
		},
		labelled::Labelled,
		recommendation::{Near, Origin},
		test_support::{Ground, tagged},
	},
};

const CUTOFF: &str = "2026-07-15T12:00:00Z";
const JUST_BEFORE_CUTOFF: &str = "2026-07-15T11:59:59Z";
const JUST_AFTER_CUTOFF: &str = "2026-07-15T12:00:01Z";

fn collaborative_filtering(score: f32, latest_listened_at: Option<Timestamp>) -> Origin {
	Origin::CollaborativeFiltering {
		latest_listened_at,
		position: 0,
		score,
	}
}

fn listened_at(rfc3339: &str) -> Option<Timestamp> {
	rfc3339.parse().ok()
}

fn shown(origin: Origin, clock: &Manual) -> String {
	label(origin, &reading(clock))
}

fn listened(rfc3339: &str, clock: &Manual) -> String {
	strip_ansi_codes(&shown(
		collaborative_filtering(1.0, listened_at(rfc3339)),
		clock,
	))
	.into_owned()
}

#[test]
fn collaborative_filtering_shows_the_score() {
	let shown = shown(collaborative_filtering(0.432_1, None), &clock_at(NOW));

	assert!(shown.contains("0.432"), "{shown}");
}

#[test]
fn a_recent_listen_shows_date_and_time() {
	let shown = listened("2026-08-10T09:30:00Z", &clock_at(NOW));

	assert!(shown.ends_with("2026-08-10 09:30"), "{shown}");
}

#[test]
fn an_old_listen_shows_only_the_date() {
	let shown = listened("2026-06-10T09:30:00Z", &clock_at(NOW));

	assert!(shown.ends_with("2026-06-10"), "{shown}");
}

#[test]
fn a_listen_exactly_a_month_ago_shows_date_and_time() {
	let shown = listened(CUTOFF, &clock_at(NOW));

	assert!(shown.ends_with("2026-07-15 12:00"), "{shown}");
}

#[test]
fn a_listen_just_before_a_month_ago_shows_only_the_date() {
	let shown = listened(JUST_BEFORE_CUTOFF, &clock_at(NOW));

	assert!(shown.ends_with("2026-07-15"), "{shown}");
}

#[test]
fn a_listen_just_after_a_month_ago_shows_date_and_time() {
	let shown = listened(JUST_AFTER_CUTOFF, &clock_at(NOW));

	assert!(shown.ends_with("2026-07-15 12:00"), "{shown}");
}

#[test]
fn the_cutoff_moves_with_the_clock() {
	let clock = clock_at(NOW);
	clock.sleep(Duration::from_hours(720));

	let shown = listened("2026-08-10T09:30:00Z", &clock);

	assert!(shown.ends_with("2026-08-10"), "{shown}");
}

#[test]
fn an_island_recommendation_shows_its_play_before_its_listener_before_its_backer() {
	let shown = shown(
		Origin::Island {
			backer: 51,
			listener: 671,
			member: 30,
			name: "touhou / speedcore".to_owned(),
			plays: 7083,
			position: 0,
			score: 1993.2,
			stay: true,
		},
		&clock_at(NOW),
	);

	let play = shown.find("7083").expect("the plays are shown");
	let listener = shown.find("671").expect("the listeners are shown");
	let backer = shown.find("51").expect("the backers are shown");

	assert!(play < listener && listener < backer, "{shown}");
	assert!(shown.contains("1993.200"), "{shown}");
}

fn listen_count(released: Option<Date>) -> Origin {
	Origin::ListenCount {
		listen: 1_259_231,
		position: 0,
		released,
		user: 85_027,
	}
}

#[test]
fn a_listen_count_recommendation_shows_its_listen_and_user_count() {
	let shown = strip_ansi_codes(&shown(listen_count(None), &clock_at(NOW))).into_owned();

	assert!(shown.contains("1259231 listen"), "{shown}");
	assert!(shown.contains("85027 user"), "{shown}");
}

#[test]
fn a_dated_listen_count_recommendation_shows_its_release_date() {
	let shown = strip_ansi_codes(&shown(
		listen_count(Date::new(2010, 5, 24).ok()),
		&clock_at(NOW),
	))
	.into_owned();

	assert!(shown.contains("2010-05-24"), "{shown}");
}

#[test]
fn an_undated_listen_count_recommendation_ends_on_its_user_count() {
	let shown = strip_ansi_codes(&shown(listen_count(None), &clock_at(NOW))).into_owned();

	assert!(shown.ends_with("85027 user"), "{shown}");
}

#[test]
fn a_weekly_recommendation_adds_nothing_to_the_mbid() {
	let shown = shown(
		Origin::WeeklyExploration {
			position: 3,
			week: Date::new(2026, 7, 12).unwrap_or_default(),
		},
		&clock_at(NOW),
	);

	assert!(shown.is_empty(), "{shown}");
}

fn forecast(near: Vec<Near>) -> Origin {
	Origin::Forecast {
		expected: 61.4,
		near,
		position: 0,
		raw: 57.2,
		redundancy: 0.0,
		support: 23,
		worth: 61.4,
	}
}

#[test]
fn a_forecast_recommendation_shows_its_expected_rating_raw_and_support() {
	let shown = shown(forecast(Vec::new()), &clock_at(NOW));

	assert!(shown.contains("61"), "{shown}");
	assert!(shown.contains("raw 57"), "{shown}");
	assert!(shown.contains("23"), "{shown}");
	assert_eq!(shown.lines().count(), 1, "{shown}");
}

fn near(mbid: u8, quality: u8) -> Near {
	Near {
		quality,
		recording: Labelled::new(Source::from_bytes([mbid; 16]), None),
	}
}

#[test]
fn a_forecast_recommendation_names_what_it_is_near_by_the_title_the_library_gives() {
	let ground = Ground::new("label_near_titled");
	let recording = ground.place().recording;
	tagged(recording, Source::from_bytes([1; 16]), "Mela!", "");

	let shown = strip_ansi_codes(&label(
		forecast(vec![near(1, 3)]),
		&Reader {
			clock: &clock_at(NOW),
			recording,
		},
	))
	.into_owned();

	assert_eq!(shown.lines().count(), 2, "{shown}");
	assert!(shown.ends_with("near Mela! q3"), "{shown}");
}

#[test]
fn a_recording_the_library_cannot_name_is_shown_by_its_mbid() {
	let shown = strip_ansi_codes(&shown(forecast(vec![near(2, 0)]), &clock_at(NOW))).into_owned();

	assert!(
		shown.ends_with("near 02020202-0202-0202-0202-020202020202 q0"),
		"{shown}"
	);
}

#[test]
fn a_month_ago_from_a_month_end_is_the_last_day_of_the_shorter_month() {
	for (now, at_cutoff, before_cutoff) in [
		(
			"2026-03-31T12:00:00Z",
			"2026-02-28T12:00:00Z",
			"2026-02-28T11:59:59Z",
		),
		(
			"2028-03-31T12:00:00Z",
			"2028-02-29T12:00:00Z",
			"2028-02-29T11:59:59Z",
		),
		(
			"2026-05-31T12:00:00Z",
			"2026-04-30T12:00:00Z",
			"2026-04-30T11:59:59Z",
		),
	] {
		let clock = clock_at(now);

		assert!(
			listened(at_cutoff, &clock).ends_with(" 12:00"),
			"{now} {at_cutoff}"
		);
		assert!(
			!listened(before_cutoff, &clock).contains(':'),
			"{now} {before_cutoff}"
		);
	}
}

#[test]
fn a_clock_too_early_to_go_a_month_back_from_shows_only_the_date() {
	let shown = listened("2026-08-10T09:30:00Z", &before_jiff_range());

	assert!(shown.ends_with("2026-08-10"), "{shown}");
}
