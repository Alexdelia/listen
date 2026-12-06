use async_std::task::block_on;
use musicbrainz_rs::entity::recording::Recording;
use serde_json::json;

use crate::{
	r#match::{
		desk::Desk,
		measured::Measured,
		test_support::{Bench, failed},
		upgrade::run,
	},
	test_support::Scratch,
	world::test_support::mute,
};

#[test]
fn an_upgrade_without_a_song_to_upgrade_to_fails_before_declaring() {
	let bench = Bench::new(Vec::new(), vec![failed("boom")]);
	let scratch = Scratch::new("upgrade_without_song");
	let declaration = scratch.path().join("listen.ron");
	let recording: Recording =
		serde_json::from_value(json!({"id": "r", "title": "t"})).expect("a recording");
	let mut out = Vec::new();
	let term = mute();
	let mut desk = Desk {
		declaration: &declaration,
		out: &mut out,
		recommend: false,
		term: &term,
	};
	let measured = Measured {
		length: 239,
		mbid: "r",
		recording: &recording,
		title: "t".to_owned(),
	};

	let error = block_on(run(&bench.lookup(), &mut desk, &measured))
		.err()
		.expect("no song found");

	assert_eq!(error.to_string(), "yt-dlp failed to search t\nboom");
	assert!(!declaration.exists());
	assert_eq!(out, Vec::<u8>::new());
}
