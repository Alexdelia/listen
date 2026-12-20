use std::{collections::HashMap, ffi::OsString, path::Path};

use listen_process::test_support::Script;

use crate::{
	tag_suggestion::{model::run::scores, screen::Screen, test_support::exited},
	world::test_support::mute,
};

const PROGRAM: &str = "/cache/maest/runtime/bin/maest";
const AUDIO: &str = "/cache/prefetch/song.mp3";
const WEIGHTS: &str = "/cache/maest/weights";

fn scored(script: &Script) -> miette::Result<HashMap<String, f32>> {
	scores(
		Path::new(PROGRAM),
		Path::new(AUDIO),
		Path::new(WEIGHTS),
		script,
		&Screen::attached(&mute()),
	)
}

#[test]
fn the_runtime_is_handed_the_audio_then_the_weights_and_its_json_read_as_scores() {
	let script = Script::new(vec![exited(0, br#"{"Electronic---Vaporwave": 0.75}"#, b"")]);

	let scores = scored(&script).unwrap();

	assert_eq!(
		scores,
		HashMap::from([("Electronic---Vaporwave".to_owned(), 0.75)])
	);
	let call = &script.calls()[0];
	assert_eq!(call.program(), PROGRAM);
	assert_eq!(call.argument_slice(), [AUDIO, WEIGHTS].map(OsString::from));
}

#[test]
fn a_runtime_that_cannot_run_is_an_error() {
	let error = scored(&Script::new(Vec::new())).unwrap_err();

	assert_eq!(error.to_string(), format!("failed to execute {PROGRAM}"));
}

#[test]
fn a_failing_runtime_is_an_error_carrying_its_stderr() {
	let error = scored(&Script::new(vec![exited(1, b"", b" out of memory \n")])).unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("failed to score {AUDIO}\nout of memory")
	);
}

#[test]
fn scores_that_are_not_json_are_an_error() {
	let error = scored(&Script::new(vec![exited(0, b"not json", b"")])).unwrap_err();

	assert!(
		error
			.to_string()
			.starts_with(&format!("unreadable scores from {PROGRAM}\n"))
	);
}
