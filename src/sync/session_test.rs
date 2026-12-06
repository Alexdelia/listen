use std::{fs, sync::Arc};

use id3::{Tag, TagLike as _};
use listen_agent::test_support::Answer;
use listen_process::test_support::Script;
use listen_prompt::test_support::typing::typing;
use miette::miette;
use serde_json::json;

use crate::{
	endpoint::test_support::Local,
	library::recording::path_in,
	meta_brainz::test_support::permissive,
	streaming_source::test_support::OutputWriting,
	sync::{
		session::session,
		test_support::{Ground, NO_CREDENTIAL, exited, source, tagged, wired, world_on},
	},
	world::test_support::{Refusing, in_memory},
};

const SONG: &str = "https://music.youtube.com/watch?v=song";
const VIDEO: &str = "https://music.youtube.com/watch?v=video";

fn recording() -> Answer {
	let relation_list = [SONG, VIDEO]
		.iter()
		.map(|url| {
			json!({
				"type": "streaming",
				"type-id": "id",
				"direction": "forward",
				"url": {"id": "u", "resource": url},
			})
		})
		.collect::<Vec<_>>();

	Answer::new(
		200,
		json!({"id": source(1).to_string(), "title": "a title", "relations": relation_list})
			.to_string()
			.as_bytes(),
	)
}

fn declared(source_number: u128) -> String {
	format!("[(s: \"{}\", q: 2, playlist: [])]", source(source_number))
}

fn plain(text: &str) -> String {
	console::strip_ansi_codes(text).into_owned()
}

#[test]
fn a_declared_recording_is_fetched_downloaded_tagged_gained_and_listed() {
	let local = Local::in_turn(vec![recording()]);
	let ground = Ground::new("session_add");
	ground.declare(&declared(1));
	let output_writing = Arc::new(OutputWriting(Script::new(vec![
		exited(0, b"rsgain 3"),
		exited(0, b""),
		exited(0, b""),
	])));
	let (mut world, heard) = world_on(&local, Arc::<OutputWriting>::clone(&output_writing));

	session(&mut world, &ground.place(), &wired(false), &permissive()).unwrap();

	let program_list = output_writing
		.0
		.calls()
		.iter()
		.map(|call| call.program().to_string_lossy().into_owned())
		.collect::<Vec<_>>();
	assert_eq!(program_list, ["rsgain", "yt-dlp", "rsgain"]);
	assert!(local.server.path_list()[0].starts_with(&format!("/ws/2/recording/{}", source(1))));
	let recording = path_in(ground.recording(), source(1));
	let tag = Tag::read_from_path(&recording).unwrap();
	assert_eq!(tag.title(), Some("a title"));
	let playlist = fs::read_to_string(ground.playlist().join("+q2.m3u")).unwrap();
	assert!(playlist.ends_with(&format!("{}.mp3", source(1))));
	assert_eq!(
		plain(&heard.out.text()),
		format!(
			"file:\n+ {mbid}\n\n# q\n0:\n+ {mbid}\n1:\n+ {mbid}\n2:\n+ {mbid}\n\n",
			mbid = source(1)
		)
	);
	assert_eq!(heard.err.text(), "");
}

#[test]
fn a_removal_accepted_at_the_prompt_removes_the_recording() {
	let ground = Ground::new("session_remove_yes");
	ground.declare("[]");
	let recording = path_in(ground.recording(), source(9));
	fs::write(&recording, []).unwrap();
	let (_keyboard, term) = typing("y").expect("the keystroke is typed");
	let (mut world, heard) = in_memory();
	world.run = Arc::new(Script::new(vec![exited(0, b"rsgain 3")]));
	world.term = term;

	session(&mut world, &ground.place(), &wired(false), &permissive()).unwrap();

	assert!(!recording.exists());
	assert_eq!(
		plain(&heard.out.text()),
		format!("file:\n- {}\n\n", source(9))
	);
}

#[test]
fn a_removal_declined_at_the_prompt_stops_before_anything_changes() {
	let ground = Ground::new("session_remove_no");
	ground.declare("[]");
	let recording = path_in(ground.recording(), source(9));
	fs::write(&recording, []).unwrap();
	let (_keyboard, term) = typing("n").expect("the keystroke is typed");
	let (mut world, heard) = in_memory();
	world.term = term;

	session(&mut world, &ground.place(), &wired(false), &permissive()).unwrap();

	assert!(recording.exists());
	assert_eq!(
		plain(&heard.out.text()),
		format!("file:\n- {}\n", source(9))
	);
	assert_eq!(heard.err.text(), "");
}

#[test]
fn without_rsgain_no_replaygain_is_written_and_the_sync_still_runs() {
	let ground = Ground::new("session_no_rsgain");
	ground.declare(&declared(1));
	tagged(ground.recording(), source(1), "a title", "an artist");
	let (mut world, heard) = in_memory();

	session(&mut world, &ground.place(), &wired(false), &permissive()).unwrap();

	let err = heard.err.text();
	assert!(err.contains("no replaygain is written this run"), "{err}");
	assert!(err.contains("cannot run rsgain"), "{err}");
	assert!(ground.playlist().join("+q2.m3u").exists());
	assert_eq!(
		plain(&heard.out.text()),
		format!(
			"\n# q\n0:\n+ {mbid}\n1:\n+ {mbid}\n2:\n+ {mbid}\n\n",
			mbid = source(1)
		)
	);
}

#[test]
fn a_cache_that_cannot_be_located_is_said_and_the_sync_still_runs() {
	let ground = Ground::new("session_no_cache");
	ground.declare("[]");
	let (mut world, heard) = in_memory();
	world.run = Arc::new(Script::new(vec![exited(0, b"rsgain 3")]));
	let cache = || Err(miette!("cannot locate a cache directory"));

	session(
		&mut world,
		&ground.place_with(&cache),
		&wired(false),
		&permissive(),
	)
	.unwrap();

	assert_eq!(
		heard.err.text(),
		format!("{:?}\n", miette!("cannot locate a cache directory"))
	);
	assert_eq!(heard.out.text(), "\n");
}

#[test]
fn a_missing_rating_credential_is_said_before_anything_is_reported() {
	let ground = Ground::new("session_no_credential");
	ground.declare("[]");
	let (mut world, heard) = in_memory();
	world.run = Arc::new(Script::new(vec![exited(0, b"rsgain 3")]));

	session(&mut world, &ground.place(), &wired(true), &permissive()).unwrap();

	assert_eq!(heard.err.text(), format!("{NO_CREDENTIAL}\n"));
	assert_eq!(heard.out.text(), "\n");
}

#[test]
fn a_declaration_that_cannot_be_read_stops_the_sync_before_anything_is_said() {
	let ground = Ground::new("session_no_declaration");
	let (mut world, heard) = in_memory();

	let error = session(&mut world, &ground.place(), &wired(false), &permissive()).unwrap_err();

	assert!(error.to_string().starts_with("cannot read"));
	assert_eq!(heard.err.text(), "");
	assert_eq!(heard.out.text(), "");
}

#[test]
fn a_cache_error_that_cannot_be_said_stops_the_sync() {
	let ground = Ground::new("session_cache_refused");
	ground.declare("[]");
	let script = Arc::new(Script::new(Vec::new()));
	let (mut world, _heard) = in_memory();
	world.run = Arc::<Script>::clone(&script);
	world.err = Box::new(Refusing);
	let cache = || Err(miette!("cannot locate a cache directory"));

	assert!(
		session(
			&mut world,
			&ground.place_with(&cache),
			&wired(false),
			&permissive()
		)
		.is_err()
	);

	assert_eq!(script.calls().len(), 0);
}

#[test]
fn a_rating_credential_that_cannot_be_read_stops_the_sync() {
	let ground = Ground::new("session_credential_refused");
	ground.declare("[]");
	let script = Arc::new(Script::new(Vec::new()));
	let (mut world, _heard) = in_memory();
	world.run = Arc::<Script>::clone(&script);
	world.err = Box::new(Refusing);

	assert!(session(&mut world, &ground.place(), &wired(true), &permissive()).is_err());

	assert_eq!(script.calls().len(), 0);
}

#[test]
fn a_library_that_cannot_be_created_stops_the_sync() {
	let ground = Ground::new("session_library_refused");
	ground.declare("[]");
	fs::remove_dir(ground.recording()).unwrap();
	fs::write(ground.recording(), []).unwrap();
	let (mut world, heard) = in_memory();

	assert!(session(&mut world, &ground.place(), &wired(false), &permissive()).is_err());

	assert_eq!(heard.out.text(), "");
}

#[test]
fn a_report_that_cannot_be_written_stops_the_sync_before_any_prompt() {
	let ground = Ground::new("session_report_refused");
	ground.declare(&declared(1));
	let script = Arc::new(Script::new(Vec::new()));
	let (mut world, _heard) = in_memory();
	world.out = Box::new(Refusing);
	world.run = Arc::<Script>::clone(&script);

	assert!(session(&mut world, &ground.place(), &wired(false), &permissive()).is_err());

	assert_eq!(script.calls().len(), 0);
}

#[test]
fn a_missing_rsgain_that_cannot_be_said_stops_the_sync() {
	let ground = Ground::new("session_rsgain_refused");
	ground.declare("[]");
	let (mut world, heard) = in_memory();
	world.err = Box::new(Refusing);

	assert!(session(&mut world, &ground.place(), &wired(false), &permissive()).is_err());

	assert_eq!(heard.out.text(), "");
}

#[test]
fn a_blank_line_that_cannot_be_written_stops_the_sync_before_the_progress() {
	let ground = Ground::new("session_blank_refused");
	ground.declare("[]");
	let (mut world, heard) = in_memory();
	world.out = Box::new(Refusing);
	world.run = Arc::new(Script::new(vec![exited(0, b"rsgain 3")]));

	assert!(session(&mut world, &ground.place(), &wired(false), &permissive()).is_err());

	assert_eq!(heard.err.text(), "");
}
