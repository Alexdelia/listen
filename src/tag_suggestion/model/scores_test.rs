use std::{collections::HashMap, path::Path};

use listen_process::test_support::Script;
use listen_prompt::test_support::typing::typing;

use crate::{
	tag_suggestion::{
		model::{
			build::fingerprint,
			scores::scores,
			test_support::{plant_model, plant_runtime},
		},
		test_support::{KitParts, exited},
	},
	test_support::Scratch,
	world::test_support::mute,
};

const NOTHING_ANSWERS: &str = "http://127.0.0.1:1";
const DRY_RUN: &[u8] = include_bytes!("fixture/dry_run.log");

fn scored(
	cache_root: &Path,
	script: &Script,
	term: &console::Term,
) -> miette::Result<Option<HashMap<String, f32>>> {
	let parts = KitParts::pointed_at(NOTHING_ANSWERS);

	scores(
		Path::new("song.mp3"),
		cache_root,
		&mut parts.kit(&mut Vec::new(), script, term),
	)
}

#[test]
fn a_built_model_with_its_weights_scores_the_audio() {
	let scratch = Scratch::new("scores_ready");
	let model = scratch.path().join("maest");
	plant_model(&model);
	let script = Script::new(vec![exited(0, br#"{"Rock---Punk": 0.5}"#, b"")]);

	let scored = scored(scratch.path(), &script, &mute()).unwrap();

	assert_eq!(
		scored,
		Some(HashMap::from([("Rock---Punk".to_owned(), 0.5)]))
	);
	assert_eq!(
		script.calls()[0].program(),
		model.join("runtime").join("bin/maest").as_os_str()
	);
}

#[test]
fn a_model_build_declined_scores_nothing() {
	let scratch = Scratch::new("scores_declined");
	let script = Script::new(vec![exited(0, b"", DRY_RUN)]);
	let (_keyboard, term) = typing("n").expect("the keystroke is typed");

	assert_eq!(scored(scratch.path(), &script, &term).unwrap(), None);
}

#[test]
fn a_model_that_cannot_be_built_scores_nothing_and_is_an_error() {
	let scratch = Scratch::new("scores_unbuilt");

	let error = scored(scratch.path(), &Script::new(Vec::new()), &mute()).unwrap_err();

	assert_eq!(error.to_string(), "failed to execute nix");
}

#[test]
fn weights_that_cannot_be_fetched_are_an_error() {
	let scratch = Scratch::new("scores_no_weights");
	plant_runtime(&scratch.path().join("maest"), &fingerprint());

	let error = scored(scratch.path(), &Script::new(Vec::new()), &mute()).unwrap_err();

	assert!(
		error
			.to_string()
			.starts_with("failed to fetch http://127.0.0.1:1/")
	);
}
