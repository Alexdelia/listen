use std::{fs, os::unix::fs::symlink, path::Path};

use listen_agent::test_support::{Answer, Server};

use crate::{
	endpoint::Endpoint,
	tag_suggestion::{
		model::{
			test_support::plant_weights,
			weights::{ensure, fetch, present, url},
		},
		test_support::KitParts,
	},
	test_support::Scratch,
};

const SMALL: &str = "preprocessor_config.json";
const SMALL_SIZE: usize = 476;

fn small_path() -> String {
	format!(
		"/mtg-upf/discogs-maest-30s-pw-129e-519l/resolve/6c35f32a350f74351870937d5ae0bae1d898d1df/{SMALL}"
	)
}

fn serving(answer: Vec<Answer>) -> (Server, KitParts) {
	let server = Server::in_turn(answer).expect("a loopback port");
	let parts = KitParts::pointed_at(server.origin());

	(server, parts)
}

fn fetched(parts: &KitParts, path: &Path, size: u64) -> miette::Result<()> {
	fetch(
		&parts.agent,
		&parts.screen,
		&parts.halt,
		&url(&parts.endpoint, SMALL),
		path,
		size,
	)
}

#[test]
fn the_real_weights_are_fetched_from_the_pinned_hugging_face_revision() {
	assert_eq!(
		url(&Endpoint::real(), "config.json"),
		"https://huggingface.co/mtg-upf/discogs-maest-30s-pw-129e-519l/resolve/6c35f32a350f74351870937d5ae0bae1d898d1df/config.json"
	);
}

#[test]
fn a_weight_file_counts_as_present_only_at_its_exact_size() {
	let scratch = Scratch::new("weights_present");
	let path = scratch.path().join("config.json");
	fs::write(&path, b"1234").unwrap();

	assert!(present(&path, 4));
	assert!(!present(&path, 5));
	assert!(!present(&scratch.path().join("missing.json"), 4));
}

#[test]
fn weights_present_at_their_size_are_not_fetched() {
	let scratch = Scratch::new("weights_all_present");
	plant_weights(scratch.path());
	let (server, parts) = serving(Vec::new());

	let dir = ensure(
		scratch.path(),
		&parts.agent,
		&parts.endpoint,
		&parts.screen,
		&parts.halt,
	)
	.unwrap();

	assert_eq!(dir, scratch.path().join("weights"));
	assert_eq!(server.path_list(), Vec::<String>::new());
}

#[test]
fn a_weight_at_the_wrong_size_is_fetched_again_through_a_partial_file() {
	let scratch = Scratch::new("weights_refetched");
	plant_weights(scratch.path());
	let small = scratch.path().join("weights").join(SMALL);
	fs::write(&small, b"truncated").unwrap();
	let (server, parts) = serving(vec![Answer::new(200, &[b'x'; SMALL_SIZE])]);

	let dir = ensure(
		scratch.path(),
		&parts.agent,
		&parts.endpoint,
		&parts.screen,
		&parts.halt,
	)
	.unwrap();

	assert_eq!(dir, scratch.path().join("weights"));
	assert_eq!(server.path_list(), [small_path()]);
	assert_eq!(fs::read(&small).unwrap(), [b'x'; SMALL_SIZE]);
	assert!(!small.with_extension("partial").exists());
}

#[test]
fn a_download_of_the_wrong_size_is_refused_and_its_partial_removed() {
	let scratch = Scratch::new("weights_wrong_size");
	let path = scratch.path().join(SMALL);
	let (_server, parts) = serving(vec![Answer::new(200, b"short")]);

	let error = fetched(&parts, &path, 476).unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("{SMALL} is 5 bytes, expected 476")
	);
	assert!(!path.with_extension("partial").exists());
	assert!(!path.exists());
}

#[test]
fn a_download_refused_by_the_hub_is_an_error() {
	let scratch = Scratch::new("weights_refused");
	let (_server, parts) = serving(vec![Answer::new(404, b"")]);

	let error = fetched(&parts, &scratch.path().join(SMALL), 476).unwrap_err();

	assert_eq!(
		error.to_string(),
		format!(
			"failed to fetch {origin}{path}",
			origin = parts.endpoint.hugging_face,
			path = small_path()
		)
	);
}

#[test]
fn a_weights_dir_that_cannot_be_made_is_an_error() {
	let scratch = Scratch::new("weights_blocked");
	let blocked = scratch.path().join("weights");
	fs::write(&blocked, b"in the way").unwrap();
	let (_server, parts) = serving(Vec::new());

	let error = fetched(&parts, &blocked.join(SMALL), 476).unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot create {}", blocked.display())
	);
}

#[test]
fn a_partial_file_that_cannot_be_created_is_an_error() {
	let scratch = Scratch::new("weights_uncreatable");
	let path = scratch.path().join(SMALL);
	let partial = path.with_extension("partial");
	fs::create_dir_all(&partial).unwrap();
	let (_server, parts) = serving(vec![Answer::new(200, b"body")]);

	let error = fetched(&parts, &path, 4).unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot create {}", partial.display())
	);
}

#[test]
fn a_download_that_cannot_be_written_is_an_error() {
	let scratch = Scratch::new("weights_unwritable");
	let path = scratch.path().join(SMALL);
	symlink("/dev/full", path.with_extension("partial")).unwrap();
	let (_server, parts) = serving(vec![Answer::new(200, b"body")]);

	let error = fetched(&parts, &path, 4).unwrap_err();

	assert!(error.to_string().starts_with("failed to download "));
}

#[test]
fn a_download_that_cannot_be_moved_into_place_is_an_error() {
	let scratch = Scratch::new("weights_unmovable");
	let path = scratch.path().join(SMALL);
	fs::create_dir_all(path.join("stuck")).unwrap();
	let (_server, parts) = serving(vec![Answer::new(200, b"body")]);

	let error = fetched(&parts, &path, 4).unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot move into {}", path.display())
	);
}

#[test]
fn a_halted_download_stops_and_leaves_no_weights() {
	let scratch = Scratch::new("weights_halted");
	let (_server, parts) = serving(vec![Answer::new(200, &[b'x'; 36_729])]);
	parts.halt.halt();

	let error = ensure(
		scratch.path(),
		&parts.agent,
		&parts.endpoint,
		&parts.screen,
		&parts.halt,
	)
	.unwrap_err();

	assert!(
		error.to_string().starts_with("failed to download "),
		"{error}"
	);
	assert!(
		!scratch
			.path()
			.join("weights")
			.join("model.safetensors")
			.exists()
	);
}
