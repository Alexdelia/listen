use std::{fs, path::Path};

use musicbrainz_rs::entity::recording::Recording;
use serde_json::json;

use crate::{
	r#match::{desk::Desk, head_start::head_start, measured::Measured, test_support::Bench},
	test_support::Scratch,
	world::test_support::mute,
};

const MBID: &str = "6a04afe4-cf2f-4052-a1e5-b6eea14eaefd";
const SONG: &str = "https://music.youtube.com/watch?v=song";

fn recording() -> Recording {
	serde_json::from_value(json!({
		"id": MBID,
		"title": "Bad Apple!!",
		"length": 239_400_u32,
	}))
	.expect("a recording parses")
}

fn started(bench: &Bench, declaration: &Path) -> miette::Result<bool> {
	let recording = recording();
	let measured = Measured::of(&recording, MBID)?;
	let mut out = Vec::new();
	let term = mute();
	let desk = Desk {
		declaration,
		out: &mut out,
		recommend: false,
		term: &term,
	};

	head_start(&bench.lookup(), &desk, &measured, SONG).map(|pending| pending.is_some())
}

#[test]
fn a_recording_already_declared_starts_nothing() {
	let scratch = Scratch::new("head_start_declared");
	let declaration = scratch.path().join("listen.ron");
	fs::write(
		&declaration,
		format!("[\n\t(s: \"{MBID}\", q: 2, playlist: []),\n]\n"),
	)
	.unwrap();
	let bench = Bench::new(Vec::new(), Vec::new());

	assert!(!started(&bench, &declaration).unwrap());
	assert_eq!(bench.suggested.taken(), Vec::<Option<String>>::new());
}

#[test]
fn a_recording_not_yet_declared_starts_on_the_url() {
	let scratch = Scratch::new("head_start_undeclared");
	let declaration = scratch.path().join("listen.ron");
	fs::write(&declaration, "[\n]\n").unwrap();
	let bench = Bench::new(Vec::new(), Vec::new());

	assert!(started(&bench, &declaration).unwrap());
	assert_eq!(bench.suggested.taken(), [Some(SONG.to_owned())]);
}

#[test]
fn a_declaration_that_cannot_be_read_is_an_error() {
	let scratch = Scratch::new("head_start_unreadable");
	let absent = scratch.path().join("listen.ron");
	let bench = Bench::new(Vec::new(), Vec::new());

	assert_eq!(
		started(&bench, &absent).unwrap_err().to_string(),
		format!("cannot read {}", absent.display())
	);
}
