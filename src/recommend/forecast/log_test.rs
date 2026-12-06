use std::{
	path::Path,
	time::{Duration, SystemTime},
};

use listen_clock::test_support::Manual;

use crate::{
	declaration::Source,
	recommend::{
		forecast::{
			diversify::Pick,
			log::{Entry, path},
			shape::Near,
			test_support::{SHOWN_AT, clock, pick},
		},
		test_support::WRITTEN_STAMP,
	},
};

#[test]
fn the_log_is_the_forecast_file_under_the_cache_root() {
	assert_eq!(
		path(Path::new("/cache/root")),
		Path::new("/cache/root/forecast.jsonl")
	);
}

#[test]
fn an_entry_records_the_pick_what_scored_it_and_when_it_was_shown() {
	let near = Source::from_bytes([9; 16]);
	let shown = Pick {
		near: vec![Near {
			mbid: near,
			quality: 3,
		}],
		..pick(1, 80.0, 0)
	};

	let entry = serde_json::to_string(&Entry::of(&shown, true, clock().as_ref())).unwrap();

	assert_eq!(
		entry,
		format!(
			r#"{{"allow_known_artist":true,"diversity":20.0,"expected":80.0,"mbid":"{mbid}","near":["{near}"],"one_play":45.0,"raw":80.0,"shown_at":"{SHOWN_AT}","support":5}}"#,
			mbid = Source::from_bytes([1; 16]),
		)
	);
}

#[test]
fn a_shown_at_already_logged_is_read_and_written_back_unchanged() {
	for stamp in WRITTEN_STAMP {
		let line = format!(
			r#"{{"allow_known_artist":false,"diversity":20.0,"expected":80.0,"mbid":"{mbid}","near":[],"one_play":45.0,"raw":80.0,"shown_at":"{stamp}","support":5}}"#,
			mbid = Source::from_bytes([1; 16]),
		);

		let read: Entry = serde_json::from_str(&line).unwrap();
		let written = serde_json::to_string(&read).unwrap();

		assert_eq!(written, line);
	}
}

#[test]
fn a_shown_at_in_whole_milliseconds_is_written_with_three_digits() {
	let clock = Manual::at(
		SystemTime::UNIX_EPOCH
			.checked_add(Duration::from_millis(1_000_120))
			.unwrap(),
	);

	let entry = serde_json::to_string(&Entry::of(&pick(1, 80.0, 0), false, &clock)).unwrap();

	assert!(
		entry.contains(r#""shown_at":"1970-01-01T00:16:40.120Z""#),
		"{entry}"
	);
}
