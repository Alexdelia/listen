use std::{fs, sync::Arc};

use id3::{Tag, TagLike as _};
use listen_agent::test_support::Answer;
use listen_process::test_support::Script;

use crate::{
	endpoint::test_support::Local,
	library::recording::path_in,
	meta_brainz::test_support::permissive,
	sync::{
		refreshed::refreshed,
		test_support::{Ground, exited, source, world_on},
	},
	world::test_support::{Refusing, in_memory},
};

const RECORDING: &[u8] = br#"{"id":"00000000-0000-0000-0000-000000000001","title":"a title"}"#;

fn declared_on_disk_and_not(ground: &Ground) {
	ground.declare(&format!(
		"[(s: \"{}\", q: 2, playlist: []), (s: \"{}\", q: 2, playlist: [])]",
		source(1),
		source(2)
	));
	fs::write(path_in(ground.recording(), source(1)), []).unwrap();
}

#[test]
fn only_recordings_on_disk_get_their_metadata_then_their_gain() {
	let local = Local::in_turn(vec![Answer::new(200, RECORDING)]);
	let ground = Ground::new("refreshed_on_disk");
	declared_on_disk_and_not(&ground);
	let script = Arc::new(Script::new(vec![exited(0, b"rsgain 3"), exited(0, b"")]));
	let (mut world, heard) = world_on(&local, Arc::<Script>::clone(&script));

	refreshed(&mut world, &ground.place(), &permissive()).unwrap();

	assert_eq!(local.server.path_list().len(), 1);
	let tag = Tag::read_from_path(path_in(ground.recording(), source(1))).unwrap();
	assert_eq!(tag.title(), Some("a title"));
	let call_list = script.calls();
	assert_eq!(call_list.len(), 2);
	assert!(
		call_list[1]
			.argument_slice()
			.last()
			.unwrap()
			.to_string_lossy()
			.ends_with(&format!(".{}.mp3", source(1)))
	);
	assert_eq!(heard.err.text(), "");
	assert_eq!(heard.out.text(), "");
}

#[test]
fn a_refresh_whose_fetch_fails_says_its_errors_after_and_still_gains() {
	let local = Local::in_turn(vec![Answer::new(404, br#"{"error":"Not Found"}"#)]);
	let ground = Ground::new("refreshed_refused");
	declared_on_disk_and_not(&ground);
	let script = Arc::new(Script::new(vec![exited(0, b"rsgain 3"), exited(0, b"")]));
	let (mut world, heard) = world_on(&local, Arc::<Script>::clone(&script));

	refreshed(&mut world, &ground.place(), &permissive()).unwrap();

	assert!(heard.err.text().starts_with("\n\nerrors:\n\n"));
	assert_eq!(script.calls().len(), 2);
}

#[test]
fn a_refresh_without_rsgain_stops_before_reading_the_declaration() {
	let ground = Ground::new("refreshed_no_rsgain");
	let (mut world, heard) = in_memory();

	let error = refreshed(&mut world, &ground.place(), &permissive()).unwrap_err();

	assert!(error.to_string().starts_with("cannot run rsgain"));
	assert_eq!(heard.err.text(), "");
}

#[test]
fn a_refresh_with_rsgain_stops_at_a_declaration_it_cannot_read() {
	let ground = Ground::new("refreshed_no_declaration");
	let (mut world, _heard) = in_memory();
	world.run = Arc::new(Script::new(vec![exited(0, b"rsgain 3")]));

	let error = refreshed(&mut world, &ground.place(), &permissive()).unwrap_err();

	assert!(error.to_string().starts_with("cannot read"));
}

#[test]
fn a_refresh_whose_errors_cannot_be_said_stops_before_the_gain() {
	let local = Local::in_turn(vec![Answer::new(404, br#"{"error":"Not Found"}"#)]);
	let ground = Ground::new("refreshed_refusing");
	declared_on_disk_and_not(&ground);
	let script = Arc::new(Script::new(vec![exited(0, b"rsgain 3")]));
	let (mut world, _heard) = world_on(&local, Arc::<Script>::clone(&script));
	world.err = Box::new(Refusing);

	assert!(refreshed(&mut world, &ground.place(), &permissive()).is_err());

	assert_eq!(script.calls().len(), 1);
}
