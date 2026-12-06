use console::strip_ansi_codes;
use jiff::{Timestamp, civil::Date};

use crate::{
	declaration::Source,
	recommend::{
		labelled::Labelled,
		recommendation::{Near, Origin},
	},
};

fn collaborative_filtering(position: usize) -> Origin {
	Origin::CollaborativeFiltering {
		position,
		score: 1.0,
		latest_listened_at: None,
	}
}

fn listen_count(position: usize) -> Origin {
	Origin::ListenCount {
		listen: 1_259_231,
		user: 85_027,
		released: Date::new(2010, 5, 24).ok(),
		position,
	}
}

fn weekly(position: usize) -> Origin {
	Origin::WeeklyExploration {
		week: Date::new(2026, 7, 13).unwrap_or_default(),
		position,
	}
}

#[test]
fn a_weekly_source_is_named_after_its_week() {
	assert_eq!(
		strip_ansi_codes(&weekly(0).source()),
		"weekly-exploration 2026-07-13"
	);
}

#[test]
fn the_collaborative_filtering_source_has_no_date() {
	assert_eq!(
		strip_ansi_codes(&collaborative_filtering(0).source()),
		"collaborative-filtering"
	);
}

#[test]
fn a_listen_count_source_is_just_listenbrainz() {
	assert_eq!(strip_ansi_codes(&listen_count(0).source()), "listenbrainz");
}

#[test]
fn the_position_comes_from_the_source_it_was_read_from() {
	assert_eq!(weekly(7).position(), 7);
	assert_eq!(collaborative_filtering(51).position(), 51);
	assert_eq!(listen_count(3).position(), 3);
}

#[test]
fn the_forecast_source_is_just_forecast() {
	let forecast = Origin::Forecast {
		expected: 60.0,
		raw: 55.0,
		support: 5,
		near: Vec::new(),
		position: 4,
		worth: 60.0,
		redundancy: 0.0,
	};

	assert_eq!(strip_ansi_codes(&forecast.source()), "forecast");
	assert_eq!(forecast.position(), 4);
	assert_eq!(forecast.latest_listened_at(), None);
}

#[test]
fn an_origin_serializes_under_its_source_name() {
	let island = Origin::Island {
		name: "touhou".to_owned(),
		member: 30,
		score: 2.0,
		backer: 5,
		listener: 10,
		plays: 40,
		position: 0,
		stay: true,
	};
	let value = serde_json::to_value(&island).unwrap_or_default();

	assert_eq!(value["island"]["name"], "touhou");
	assert_eq!(value["island"]["stay"], true);
}

#[test]
fn a_near_recording_serializes_as_its_mbid_label_and_q() {
	let near = Near {
		quality: 3,
		recording: Labelled::new(Source::from_bytes([7; 16]), None),
	};
	let value = serde_json::to_value(&near).unwrap_or_default();

	assert_eq!(value["mbid"], "07070707-0707-0707-0707-070707070707");
	assert!(value["label"].is_null());
	assert_eq!(value["q"], 3_i32);
}

#[test]
fn an_island_source_is_named_after_its_island() {
	let island = Origin::Island {
		backer: 5,
		listener: 10,
		member: 30,
		name: "touhou".to_owned(),
		plays: 40,
		position: 9,
		score: 2.0,
		stay: false,
	};

	assert_eq!(strip_ansi_codes(&island.source()), "island touhou");
	assert_eq!(island.position(), 9);
	assert_eq!(island.latest_listened_at(), None);
}

#[test]
fn only_collaborative_filtering_knows_when_it_was_last_listened_to() {
	let at = Timestamp::from_second(1_700_000_000).ok();
	let listened = Origin::CollaborativeFiltering {
		latest_listened_at: at,
		position: 2,
		score: 0.5,
	};

	assert_eq!(listened.latest_listened_at(), at);
	assert_eq!(weekly(0).latest_listened_at(), None);
	assert_eq!(listen_count(0).latest_listened_at(), None);
	assert_eq!(collaborative_filtering(0).latest_listened_at(), None);
}

#[test]
fn a_date_serializes_as_year_month_day() {
	let week = serde_json::to_value(weekly(0)).unwrap_or_default();
	let released = serde_json::to_value(listen_count(0)).unwrap_or_default();

	assert_eq!(week["weekly_exploration"]["week"], "2026-07-13");
	assert_eq!(released["listen_count"]["released"], "2010-05-24");
}
