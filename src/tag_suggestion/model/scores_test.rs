use std::{
	collections::HashMap,
	path::{Path, PathBuf},
};

use listen_process::test_support::Script;

use crate::{
	tag_suggestion::{
		model::{
			build::{DIR, PROGRAM, fingerprint},
			scores::scores,
			test_support::{plant_model, plant_runtime},
		},
		test_support::{KitParts, exited},
	},
	test_support::Scratch,
	world::test_support::mute,
};

const NOTHING_ANSWERS: &str = "http://127.0.0.1:1";

fn program(cache_root: &Path) -> PathBuf {
	cache_root.join(DIR).join("runtime").join(PROGRAM)
}

fn scored(cache_root: &Path, script: &Script) -> miette::Result<HashMap<String, f32>> {
	let parts = KitParts::pointed_at(NOTHING_ANSWERS);
	let mut out = Vec::new();
	let term = mute();

	scores(
		Path::new("song.mp3"),
		&program(cache_root),
		cache_root,
		&parts.kit(&mut out, script, &term),
	)
}

#[test]
fn a_built_model_with_its_weights_scores_the_audio() {
	let scratch = Scratch::new("scores_ready");
	let model = scratch.path().join("maest");
	plant_model(&model);
	let script = Script::new(vec![exited(0, br#"{"Rock---Punk": 0.5}"#, b"")]);

	let scored = scored(scratch.path(), &script).unwrap();

	assert_eq!(scored, HashMap::from([("Rock---Punk".to_owned(), 0.5)]));
	assert_eq!(
		script.calls()[0].program(),
		model.join("runtime").join("bin/maest").as_os_str()
	);
}

#[test]
fn weights_that_cannot_be_fetched_are_an_error() {
	let scratch = Scratch::new("scores_no_weights");
	plant_runtime(&scratch.path().join("maest"), &fingerprint());

	let error = scored(scratch.path(), &Script::new(Vec::new())).unwrap_err();

	assert!(
		error
			.to_string()
			.starts_with("failed to fetch http://127.0.0.1:1/")
	);
}
