use async_std::task::block_on;
use musicbrainz_rs::entity::recording::Recording;
use serde_json::json;

use crate::r#match::{
	test_support::{Bench, Scratch, failed},
	upgrade::run,
};

#[test]
fn an_upgrade_without_a_song_to_upgrade_to_fails_before_declaring() {
	let bench = Bench::new(Vec::new(), vec![failed("boom")]);
	let scratch = Scratch::new("upgrade_without_song");
	let declaration = scratch.path().join("listen.ron");
	let recording: Recording =
		serde_json::from_value(json!({"id": "r", "title": "t"})).expect("a recording");

	let error = block_on(run(
		&bench.lookup(),
		&recording,
		"t",
		239,
		&declaration,
		"r",
		false,
	))
	.err()
	.expect("no song found");

	assert_eq!(error.to_string(), "yt-dlp failed to search t\nboom");
	assert!(!declaration.exists());
}
