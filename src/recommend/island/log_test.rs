use std::path::Path;

use jiff::Timestamp;

use crate::{
	declaration::Source,
	recommend::{
		island::log::{Entry, path},
		test_support::WRITTEN_STAMP,
	},
};

fn entry() -> Entry {
	Entry {
		allow_known_artist: true,
		backer: 51,
		granularity: 1.0,
		island: "touhou / speedcore".to_owned(),
		listener: 671,
		mbid: Source::from_bytes([7; 16]),
		member: 30,
		plays: 7083,
		popularity_damp: 1.0 / 3.0,
		score: 1993.2,
		shown_at: Timestamp::from_second(1_000).unwrap(),
		stay: true,
	}
}

#[test]
fn an_entry_survives_a_round_trip() {
	let line = serde_json::to_string(&entry()).unwrap();
	let read: Entry = serde_json::from_str(&line).unwrap();
	let sent = entry();

	assert!(read.allow_known_artist);
	assert_eq!(read.backer, sent.backer);
	assert!((read.granularity - sent.granularity).abs() < f64::EPSILON);
	assert_eq!(read.island, sent.island);
	assert_eq!(read.listener, sent.listener);
	assert_eq!(read.mbid, sent.mbid);
	assert_eq!(read.member, sent.member);
	assert_eq!(read.plays, sent.plays);
	assert!((read.popularity_damp - sent.popularity_damp).abs() < f32::EPSILON);
	assert!((read.score - sent.score).abs() < f32::EPSILON);
	assert_eq!(read.shown_at, sent.shown_at);
	assert_eq!(read.stay, sent.stay);
}

#[test]
fn a_line_logged_before_known_artists_could_be_allowed_still_reads_as_excluding_them() {
	let line = r#"{"mbid":"0ad8a5e9-3a8d-43a9-bd65-aedb04a95e99","island":"touhou","member":66,"score":4.746328,"backer":56,"listener":3182,"plays":38635,"popularity_damp":0.0,"granularity":1.5,"stay":true,"shown_at":"2026-10-04T16:06:32.427518647Z"}"#;

	let read: Option<Entry> = serde_json::from_str(line).ok();

	assert!(read.is_some_and(|entry| !entry.allow_known_artist));
}

#[test]
fn the_island_is_logged_by_name_because_its_number_is_not_stable() {
	let line = serde_json::to_string(&entry()).unwrap();

	assert!(line.contains("touhou / speedcore"), "{line}");
}

#[test]
fn the_log_is_the_recommended_file_under_the_cache_root() {
	assert_eq!(
		path(Path::new("/cache/root")),
		Path::new("/cache/root/recommended.jsonl")
	);
}

#[test]
fn a_shown_at_already_logged_is_read_and_written_back_unchanged() {
	for stamp in WRITTEN_STAMP {
		let line = format!(
			r#"{{"mbid":"0ad8a5e9-3a8d-43a9-bd65-aedb04a95e99","island":"touhou","member":66,"score":4.746328,"backer":56,"listener":3182,"plays":38635,"popularity_damp":0.0,"granularity":1.5,"stay":true,"shown_at":"{stamp}"}}"#
		);

		let read: Entry = serde_json::from_str(&line).unwrap();
		let written = serde_json::to_string(&read).unwrap();

		assert!(
			written.contains(&format!(r#""shown_at":"{stamp}""#)),
			"{written}"
		);
	}
}
