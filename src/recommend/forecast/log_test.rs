use std::path::Path;

use crate::{
	declaration::Source,
	recommend::forecast::{
		diversify::Pick,
		log::{Entry, path},
		shape::Near,
		test_support::{SHOWN_AT, clock, pick},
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
