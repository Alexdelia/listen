use async_std::task::block_on;
use listen_agent::test_support::Answer;
use musicbrainz_rs::entity::recording::Recording;
use serde_json::json;

use crate::{
	endpoint::Endpoint,
	r#match::{
		find::{Found, song::song},
		lookup::Lookup,
		test_support::{Bench, SONG_LINE, failed, printed},
		verify::watch,
	},
};

const MBID: &str = "6a04afe4-cf2f-4052-a1e5-b6eea14eaefd";
const VIDEO_LINE: &str = "Bad Apple!! (PV)\tNA\tNA\tvideo\tNA\n";

fn uncredited() -> Recording {
	serde_json::from_value(json!({"id": MBID, "title": "Bad Apple!!"})).expect("a recording")
}

fn found(lookup: &Lookup<'_>, recording: &Recording) -> miette::Result<Found> {
	block_on(song(lookup, recording, "Bad Apple!!", 239, MBID))
}

#[test]
fn the_first_candidate_that_is_the_song_is_found() {
	let bench = Bench::new(
		vec![Answer::new(200, br#"{"id":"a1","name":"Ateam"}"#)],
		vec![
			printed("clip\ngone\nsong\n"),
			printed(""),
			printed(VIDEO_LINE),
			failed("unavailable"),
			printed(SONG_LINE),
		],
	);
	let credited = serde_json::from_value(json!({
		"id": MBID,
		"title": "Bad Apple!!",
		"artist-credit": [{"name": "Ateam", "artist": {"id": "a1", "name": "Ateam"}}],
	}))
	.expect("a recording");

	let found = found(&bench.lookup(), &credited).expect("a match");

	assert_eq!(found.url, watch("song"));
	assert_eq!(found.info.duration, Some(239));
	assert_eq!(bench.script.calls().len(), 5);
}

#[test]
fn no_match_lists_the_misses_under_the_recording_on_musicbrainz() {
	let bench = Bench::new(
		Vec::new(),
		vec![
			printed("clip\nlong\n"),
			printed(VIDEO_LINE),
			printed("Bad Apple!!\tAteam\t250\tsong\tNA\n"),
		],
	);

	let error = found(&bench.lookup(), &uncredited())
		.err()
		.expect("no match");

	assert_eq!(
		error.to_string(),
		format!(
			"no exact music.youtube.com match for Bad Apple!!\n{origin}/recording/{MBID}\n{long} +11s\n{clip} video",
			origin = bench.local.endpoint.musicbrainz_web,
			long = watch("long"),
			clip = watch("clip"),
		)
	);
}

#[test]
fn the_real_endpoint_points_a_miss_at_musicbrainz_org() {
	let bench = Bench::new(Vec::new(), vec![printed("")]);
	let endpoint = Endpoint::real();
	let lookup = Lookup {
		endpoint: &endpoint,
		..bench.lookup()
	};

	let error = found(&lookup, &uncredited()).err().expect("no candidate");

	assert_eq!(
		error.to_string(),
		format!(
			"no exact music.youtube.com match for Bad Apple!!\nhttps://musicbrainz.org/recording/{MBID}"
		)
	);
}

#[test]
fn a_failing_search_fails_the_lookup() {
	let bench = Bench::new(Vec::new(), vec![failed("boom")]);

	assert!(found(&bench.lookup(), &uncredited()).is_err());
}

#[test]
fn a_candidate_yt_dlp_cannot_verify_fails_the_lookup() {
	let bench = Bench::new(Vec::new(), vec![printed("song\n")]);

	assert!(found(&bench.lookup(), &uncredited()).is_err());
}
