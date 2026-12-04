use std::fs;

use crate::{
	recommend::{
		target::{Target, known, parse, resolve},
		test_support::Ground,
	},
	world::test_support::{Refusing, mute},
};

const MBID: &str = "beff21d3-88c7-4ee0-8b7a-40b6db22c6d7";

fn remembering(ground: &Ground, name: &str) {
	fs::write(ground.cache().join("username"), name).unwrap();
}

#[test]
fn an_mbid_is_an_artist() {
	assert!(matches!(
		parse(MBID),
		Target::Artist(mbid) if mbid.to_string() == MBID
	));
}

#[test]
fn anything_else_is_a_username() {
	assert!(matches!(
		parse("alexdelia"),
		Target::Username(username) if username == "alexdelia"
	));
}

#[test]
fn a_truncated_mbid_is_not_an_artist() {
	assert!(matches!(parse("beff21d3-88c7"), Target::Username(_)));
}

#[test]
fn a_known_artist_target_needs_no_cache() {
	let ground = Ground::new("target_known_artist");

	assert!(matches!(
		known(ground.cache(), Some(MBID)),
		Ok(Target::Artist(_))
	));
}

#[test]
fn a_known_username_is_taken_as_given() {
	let ground = Ground::new("target_known_username");

	assert!(matches!(
		known(ground.cache(), Some("alexdelia")),
		Ok(Target::Username(username)) if username == "alexdelia"
	));
}

#[test]
fn no_target_is_the_username_remembered() {
	let ground = Ground::new("target_known_remembered");
	remembering(&ground, "alexdelia\n");

	assert!(matches!(
		known(ground.cache(), None),
		Ok(Target::Username(username)) if username == "alexdelia"
	));
}

#[test]
fn no_target_and_nothing_remembered_says_how_to_name_one() {
	let ground = Ground::new("target_known_nothing");

	let error = known(ground.cache(), None).err().unwrap();

	assert_eq!(error.to_string(), "no listenbrainz username remembered");
	assert!(
		error
			.help()
			.unwrap()
			.to_string()
			.contains("recommend --json <username>")
	);
}

#[test]
fn a_username_the_cache_cannot_read_stops_the_target() {
	let ground = Ground::new("target_known_unreadable");
	fs::create_dir_all(ground.cache().join("username")).unwrap();

	let error = known(ground.cache(), None).err().unwrap();

	assert!(error.to_string().starts_with("cannot read "), "{error}");
}

#[test]
fn an_artist_target_is_resolved_without_touching_the_cache() {
	let ground = Ground::new("target_resolve_artist");

	let target = resolve(ground.cache(), &mute(), &mut Refusing, Some(MBID)).unwrap();

	assert!(matches!(target, Target::Artist(mbid) if mbid.to_string() == MBID));
	assert!(!ground.cache().join("username").exists());
}

#[test]
fn a_username_named_on_the_command_line_is_remembered() {
	let ground = Ground::new("target_resolve_named");

	let target = resolve(ground.cache(), &mute(), &mut Vec::new(), Some("alexdelia")).unwrap();

	assert!(matches!(target, Target::Username(username) if username == "alexdelia"));
	assert_eq!(
		fs::read_to_string(ground.cache().join("username")).unwrap(),
		"alexdelia"
	);
}

#[test]
fn no_target_resolves_to_the_username_remembered() {
	let ground = Ground::new("target_resolve_remembered");
	remembering(&ground, "alexdelia");

	let target = resolve(ground.cache(), &mute(), &mut Vec::new(), None).unwrap();

	assert!(matches!(target, Target::Username(username) if username == "alexdelia"));
}
