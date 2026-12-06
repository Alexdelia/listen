use std::{ffi::OsString, sync::Arc};

use console::strip_ansi_codes;
use listen_agent::test_support::Answer;
use listen_process::test_support::Script;
use listen_prompt::test_support::typing::typing;
use miette::miette;
use musicbrainz_rs::entity::recording::Recording;
use serde_json::json;

use crate::{
	r#match::Suggest as _,
	streaming_source::test_support::OutputWriting,
	tag_suggestion::{
		model::test_support::plant_model,
		test_support::{Stage, exited},
	},
	world::test_support::{RefusingOn, mute},
};

const MBID: &str = "6a04afe4-cf2f-4052-a1e5-b6eea14eaefd";
const SONG: &str = "https://music.youtube.com/watch?v=song";
const STYLE: [&str; 9] = [
	"Vaporwave",
	"Synthwave",
	"Ambient",
	"House",
	"Techno",
	"Trance",
	"Downtempo",
	"Electro",
	"Breakbeat",
];
const DRY_RUN: &[u8] = include_bytes!("model/fixture/dry_run.log");

struct Heard {
	err: String,
	out: String,
	result: miette::Result<()>,
}

fn recording(id: &str) -> Recording {
	serde_json::from_value(json!({
		"id": id,
		"title": "Bad Apple!!",
		"genres": [{"name": "Vaporwave"}],
		"tags": [{"name": " City Pop ", "count": 1}],
	}))
	.expect("a recording parses")
}

fn scores() -> Vec<u8> {
	let scored = STYLE
		.iter()
		.zip(1_u8..)
		.map(|(style, rank)| {
			(
				format!("Electronic---{style}"),
				json!(1.0_f64 - f64::from(rank) / 20.0_f64),
			)
		})
		.collect::<serde_json::Map<_, _>>();

	serde_json::to_vec(&scored).expect("the scores serialize")
}

fn vocabulary() -> Answer {
	let listed = STYLE.join("\n");

	Answer::new(200, listed.as_bytes())
}

fn ready(stage: &Stage) {
	plant_model(&stage.scratch.path().join("maest"));
}

fn heard(stage: &Stage, run: Arc<dyn listen_process::Run>, id: &str, url: Option<&str>) -> Heard {
	let suggester = stage.suggester(run, mute());
	let mut out = Vec::new();
	let mut err = Vec::new();

	let result = suggester.suggest(&recording(id), url, &mut out, &mut err);

	Heard {
		err: strip_ansi_codes(&String::from_utf8(err).unwrap()).into_owned(),
		out: strip_ansi_codes(&String::from_utf8(out).unwrap()).into_owned(),
		result,
	}
}

#[test]
fn tag_suggestion_turned_off_does_nothing_at_all() {
	let stage = Stage::new("suggest_off", Vec::new());
	let script = Arc::new(Script::new(Vec::new()));
	let mut suggester = stage.suggester(Arc::<Script>::clone(&script), mute());
	suggester.enabled = false;
	let mut out = Vec::new();
	let mut err = Vec::new();

	suggester
		.suggest(&recording(MBID), Some(SONG), &mut out, &mut err)
		.unwrap();

	assert_eq!((out, err), (Vec::new(), Vec::new()));
	assert_eq!(script.calls(), Vec::new());
	assert_eq!(stage.server.path_list(), Vec::<String>::new());
}

#[test]
fn a_recording_without_a_streaming_url_says_so_under_the_label() {
	let stage = Stage::new("suggest_no_url", Vec::new());

	let heard = heard(&stage, Arc::new(Script::new(Vec::new())), MBID, None);

	heard.result.unwrap();
	assert_eq!(heard.out, "genre  no streaming url to listen to\n");
	assert_eq!(heard.err, "");
}

#[test]
fn a_recording_heard_through_the_model_lists_its_eight_best_genres_carried_ones_marked() {
	let stage = Stage::new("suggest_full", vec![vocabulary()]);
	ready(&stage);
	let runner = Arc::new(OutputWriting(Script::new(vec![
		exited(0, b"", b""),
		exited(0, &scores(), b""),
	])));

	let heard = heard(
		&stage,
		Arc::<OutputWriting>::clone(&runner),
		MBID,
		Some(SONG),
	);

	heard.result.unwrap();
	assert_eq!(heard.err, "");
	let row = heard.out.lines().collect::<Vec<_>>();
	assert_eq!(row.len(), 9);
	assert_eq!(row[0], "genre");
	assert_eq!(row[1], "  vaporwave  95%  on musicbrainz");
	assert_eq!(row[8], "  electro    60%");
	let program = runner
		.0
		.calls()
		.iter()
		.map(|call| call.program().to_owned())
		.collect::<Vec<_>>();
	assert_eq!(program[0], OsString::from("yt-dlp"));
	assert!(
		program[1]
			.to_string_lossy()
			.ends_with("maest/runtime/bin/maest")
	);
	assert_eq!(stage.server.path_list(), ["/ws/2/genre/all?fmt=txt"]);
}

#[test]
fn a_model_build_declined_suggests_nothing_more() {
	let stage = Stage::new("suggest_declined", Vec::new());
	let runner = Arc::new(OutputWriting(Script::new(vec![
		exited(0, b"", b""),
		exited(0, b"", DRY_RUN),
	])));
	let (_keyboard, term) = typing("n").expect("the keystroke is typed");
	let suggester = stage.suggester(runner, term);
	let mut out = Vec::new();

	suggester
		.suggest(&recording(MBID), Some(SONG), &mut out, &mut Vec::new())
		.unwrap();

	assert!(
		strip_ansi_codes(&String::from_utf8(out).unwrap())
			.starts_with("the tag suggestion model needs 2 derivation(s)")
	);
	assert_eq!(stage.server.path_list(), Vec::<String>::new());
}

#[test]
fn a_url_that_cannot_be_prefetched_is_one_warning_with_its_cause() {
	let stage = Stage::new("suggest_unprefetched", Vec::new());

	let heard = heard(
		&stage,
		Arc::new(Script::new(Vec::new())),
		MBID,
		Some("https://unsupported.example/track"),
	);

	heard.result.unwrap();
	assert_eq!(heard.out, "");
	assert!(heard.err.starts_with("no tag suggestion\n"));
	assert!(
		heard
			.err
			.contains("cannot prefetch https://unsupported.example/track")
	);
}

#[test]
fn a_recording_whose_id_is_no_mbid_is_one_warning() {
	let stage = Stage::new("suggest_no_mbid", Vec::new());

	let heard = heard(
		&stage,
		Arc::new(Script::new(Vec::new())),
		"not-an-mbid",
		Some(SONG),
	);

	heard.result.unwrap();
	assert!(heard.err.contains("not-an-mbid is not an mbid"));
}

#[test]
fn a_cache_that_cannot_be_located_is_one_warning() {
	let stage = Stage::new("suggest_no_cache", Vec::new());
	let unlocated = || Err(miette!("cannot locate a cache directory"));
	let mut suggester = stage.suggester(Arc::new(Script::new(Vec::new())), mute());
	suggester.cache = &unlocated;
	let mut err = Vec::new();

	suggester
		.suggest(&recording(MBID), Some(SONG), &mut Vec::new(), &mut err)
		.unwrap();

	assert!(
		String::from_utf8(err)
			.unwrap()
			.contains("cannot locate a cache directory")
	);
}

#[test]
fn a_genre_list_that_cannot_be_fetched_is_one_warning() {
	let stage = Stage::new("suggest_no_vocabulary", vec![Answer::new(503, b"")]);
	ready(&stage);
	let runner = Arc::new(OutputWriting(Script::new(vec![
		exited(0, b"", b""),
		exited(0, &scores(), b""),
	])));

	let heard = heard(&stage, runner, MBID, Some(SONG));

	heard.result.unwrap();
	assert_eq!(heard.out, "");
	assert!(heard.err.contains("failed to fetch http://127.0.0.1:"));
}

#[test]
fn a_warning_that_cannot_be_written_is_an_error() {
	let stage = Stage::new("suggest_unwarned", Vec::new());
	let suggester = stage.suggester(Arc::new(Script::new(Vec::new())), mute());

	let error = suggester
		.suggest(
			&recording(MBID),
			Some("https://unsupported.example/track"),
			&mut Vec::new(),
			&mut RefusingOn("no tag suggestion"),
		)
		.unwrap_err();

	assert_eq!(error.to_string(), "refused");
}

#[test]
fn a_model_that_cannot_be_built_is_one_warning() {
	let stage = Stage::new("suggest_unbuilt", Vec::new());
	let runner = Arc::new(OutputWriting(Script::new(vec![exited(0, b"", b"")])));

	let heard = heard(&stage, runner, MBID, Some(SONG));

	heard.result.unwrap();
	assert!(heard.err.starts_with("no tag suggestion\n"));
	assert!(heard.err.contains("failed to execute nix"));
}
