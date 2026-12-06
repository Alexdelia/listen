use std::{
	collections::HashSet,
	fs,
	path::Path,
	time::{Duration, SystemTime},
};

use listen_agent::test_support::{Answer, Server};
use listen_clock::test_support::Manual;

use crate::{
	endpoint::Endpoint,
	tag_suggestion::{
		test_support::KitParts,
		vocabulary::{cached_at, load, names, url},
	},
	test_support::Scratch,
};

const DAY: Duration = Duration::from_hours(24);
const GENRE_PATH: &str = "/ws/2/genre/all?fmt=txt";

fn set(listed: &[&str]) -> HashSet<String> {
	listed.iter().map(|name| (*name).to_owned()).collect()
}

fn cache(cache_root: &Path, listed: &str) -> SystemTime {
	let path = cached_at(cache_root);
	listen_cache::prepare(&path).unwrap();
	fs::write(&path, listed).unwrap();

	fs::metadata(&path).unwrap().modified().unwrap()
}

fn loaded(
	cache_root: &Path,
	answer: Vec<Answer>,
	now: SystemTime,
) -> (miette::Result<HashSet<String>>, Vec<String>) {
	let server = Server::in_turn(answer).expect("a loopback port");
	let parts = KitParts::pointed_at(server.origin());

	let vocabulary = load(cache_root, &parts.agent, &parts.endpoint, &Manual::at(now));

	(vocabulary, server.path_list())
}

#[test]
fn the_genre_list_is_read_one_lowercased_name_per_line() {
	assert_eq!(
		names("Vaporwave\n\n  city pop \nJ-Core\n"),
		set(&["vaporwave", "city pop", "j-core"])
	);
}

#[test]
fn the_real_genre_list_is_the_one_musicbrainz_serves_as_text() {
	assert_eq!(
		url(&Endpoint::real()),
		"https://musicbrainz.org/ws/2/genre/all?fmt=txt"
	);
}

#[test]
fn a_genre_list_fetched_within_thirty_days_is_read_from_the_cache() {
	let scratch = Scratch::new("vocabulary_fresh");
	let written = cache(scratch.path(), "Vaporwave\n");

	let (vocabulary, path_list) = loaded(scratch.path(), Vec::new(), written + DAY);

	assert_eq!(vocabulary.unwrap(), set(&["vaporwave"]));
	assert_eq!(path_list, Vec::<String>::new());
}

#[test]
fn a_genre_list_older_than_thirty_days_is_fetched_again_and_kept() {
	let scratch = Scratch::new("vocabulary_stale");
	let written = cache(scratch.path(), "Vaporwave\n");

	let (vocabulary, path_list) = loaded(
		scratch.path(),
		vec![Answer::new(200, b"city pop\n")],
		written + 31 * DAY,
	);

	assert_eq!(vocabulary.unwrap(), set(&["city pop"]));
	assert_eq!(path_list, [GENRE_PATH]);
	assert_eq!(
		fs::read_to_string(cached_at(scratch.path())).unwrap(),
		"city pop\n"
	);
}

#[test]
fn a_missing_genre_list_is_fetched_and_kept() {
	let scratch = Scratch::new("vocabulary_missing");

	let (vocabulary, path_list) = loaded(
		scratch.path(),
		vec![Answer::new(200, b"J-Core\n")],
		SystemTime::UNIX_EPOCH,
	);

	assert_eq!(vocabulary.unwrap(), set(&["j-core"]));
	assert_eq!(path_list, [GENRE_PATH]);
	assert!(cached_at(scratch.path()).exists());
}

#[test]
fn a_stale_genre_list_still_serves_when_the_fetch_fails() {
	let scratch = Scratch::new("vocabulary_stale_offline");
	let written = cache(scratch.path(), "Vaporwave\n");

	let (vocabulary, _path_list) = loaded(
		scratch.path(),
		vec![Answer::new(503, b"")],
		written + 31 * DAY,
	);

	assert_eq!(vocabulary.unwrap(), set(&["vaporwave"]));
}

#[test]
fn a_missing_genre_list_that_cannot_be_fetched_is_an_error() {
	let scratch = Scratch::new("vocabulary_offline");

	let (vocabulary, _path_list) = loaded(
		scratch.path(),
		vec![Answer::new(503, b"")],
		SystemTime::UNIX_EPOCH,
	);

	assert!(
		vocabulary
			.unwrap_err()
			.to_string()
			.starts_with("failed to fetch http://127.0.0.1:")
	);
}

#[test]
fn a_genre_list_that_is_not_text_is_an_error() {
	let scratch = Scratch::new("vocabulary_unreadable_body");

	let (vocabulary, _path_list) = loaded(
		scratch.path(),
		vec![Answer::new(200, b"\xff\xfe")],
		SystemTime::UNIX_EPOCH,
	);

	assert!(
		vocabulary
			.unwrap_err()
			.to_string()
			.starts_with("failed to read http://127.0.0.1:")
	);
}

#[test]
fn a_cached_genre_list_that_cannot_be_read_is_an_error() {
	let scratch = Scratch::new("vocabulary_unreadable_cache");
	let path = cached_at(scratch.path());
	fs::create_dir_all(&path).unwrap();

	let (vocabulary, _path_list) = loaded(scratch.path(), Vec::new(), SystemTime::UNIX_EPOCH);

	assert_eq!(
		vocabulary.unwrap_err().to_string(),
		format!("cannot read {}", path.display())
	);
}
