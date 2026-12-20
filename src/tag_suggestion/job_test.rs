use std::{fs, path::Path, sync::Arc, thread};

use console::strip_ansi_codes;
use listen_process::{
	Run,
	test_support::{Gate, Hanging, Script},
};

use crate::{
	r#match::Suggest as _,
	streaming_source::test_support::OutputWriting,
	tag_suggestion::{
		model::test_support::plant_model,
		test_support::{MBID, SONG, Stage, exited, recording, scores, vocabulary},
	},
	world::test_support::mute,
};

const OTHER: &str = "0b6c2a5e-6f5f-4d0e-9d3a-3f1f2f3c4d5e";

fn plant(path: &Path, body: &[u8]) {
	listen_cache::prepare(path).unwrap();
	fs::write(path, body).unwrap();
}

fn of_the_recording(dir: &Path) -> Vec<String> {
	let mut name_list = fs::read_dir(dir)
		.unwrap()
		.map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
		.filter(|name| name.starts_with(MBID))
		.collect::<Vec<_>>();
	name_list.sort();
	name_list
}

fn heard_through() -> OutputWriting {
	OutputWriting(Script::new(vec![
		exited(0, b"", b""),
		exited(0, &scores(), b""),
	]))
}

fn genre_list_asked_for(stage: &Stage) {
	while stage.server.path_list().is_empty() {
		thread::yield_now();
	}
}

fn text(bytes: Vec<u8>) -> String {
	strip_ansi_codes(&String::from_utf8(bytes).unwrap()).into_owned()
}

#[test]
fn a_job_dropped_mid_download_halts_it_and_leaves_no_file_of_the_recording() {
	let stage = Stage::new("job_dropped_mid_download", Vec::new());
	let prefetch = stage.scratch.path().join("prefetch");
	let partial = prefetch.join("partial");
	let other = prefetch.join(format!("{OTHER}.mp3"));
	plant(&prefetch.join(format!("{MBID}.mp3")), b"mp3");
	plant(
		&prefetch.join(format!("{MBID}.url")),
		b"https://elsewhere.example/",
	);
	plant(&partial.join(format!("{MBID}.mp3")), b"mp3");
	plant(&partial.join(format!("{MBID}.mp3.part")), b"mp3");
	plant(&other, b"mp3");
	let hanging = Arc::new(Hanging::default());
	let suggester = stage.suggester(Arc::<Hanging>::clone(&hanging), mute());

	let pending = suggester.start(&recording(MBID), Some(SONG));
	hanging.entered();
	drop(pending);

	assert_eq!(hanging.calls()[0].program(), "yt-dlp");
	assert_eq!(of_the_recording(&prefetch), Vec::<String>::new());
	assert_eq!(of_the_recording(&partial), Vec::<String>::new());
	assert!(other.exists());
}

#[test]
fn a_job_attached_mid_download_lets_it_finish_then_lists_the_rows() {
	let stage = Stage::new("job_attached_mid_download", vec![vocabulary()]);
	plant_model(&stage.scratch.path().join("maest"));
	let gate = Arc::new(Gate::new(Arc::new(heard_through())));
	let suggester = stage.suggester(Arc::<Gate>::clone(&gate), mute());
	let mut out = Vec::new();
	let mut err = Vec::new();

	let pending = suggester.start(&recording(MBID), Some(SONG));
	gate.entered();
	thread::scope(|scope| {
		let attaching = scope.spawn(|| pending.attach(&mut out, &mut err));
		gate.open();
		attaching.join().unwrap().unwrap();
	});

	let shown = text(out);
	let row = shown.lines().collect::<Vec<_>>();
	assert_eq!(row.len(), 9);
	assert_eq!(row[0], "genre");
	assert_eq!(row[1], "  vaporwave  95%  on musicbrainz");
	assert_eq!(text(err), "");
}

#[test]
fn a_job_dropped_after_its_rows_were_found_leaves_no_file_of_the_recording() {
	let stage = Stage::new("job_dropped_after_rows", vec![vocabulary()]);
	plant_model(&stage.scratch.path().join("maest"));
	let runner: Arc<dyn Run> = Arc::new(heard_through());
	let suggester = stage.suggester(runner, mute());

	let prefetch = stage.scratch.path().join("prefetch");

	let pending = suggester.start(&recording(MBID), Some(SONG));
	genre_list_asked_for(&stage);
	assert_eq!(
		of_the_recording(&prefetch),
		[format!("{MBID}.mp3"), format!("{MBID}.url")]
	);
	drop(pending);

	assert_eq!(of_the_recording(&prefetch), Vec::<String>::new());
}

#[test]
fn a_job_attached_after_its_rows_were_found_lists_only_the_rows() {
	let stage = Stage::new("job_attached_after_rows", vec![vocabulary()]);
	plant_model(&stage.scratch.path().join("maest"));
	let runner: Arc<dyn Run> = Arc::new(heard_through());
	let suggester = stage.suggester(runner, mute());
	let mut out = Vec::new();
	let mut err = Vec::new();

	let pending = suggester.start(&recording(MBID), Some(SONG));
	genre_list_asked_for(&stage);
	pending.attach(&mut out, &mut err).unwrap();

	let shown = text(out);
	let row = shown.lines().collect::<Vec<_>>();
	assert_eq!(row.len(), 9);
	assert_eq!(row[0], "genre");
	assert_eq!(text(err), "");
}

#[test]
fn a_download_that_fails_is_one_warning_once_attached() {
	let stage = Stage::new("job_download_fails", Vec::new());
	let runner: Arc<dyn Run> = Arc::new(OutputWriting(Script::new(vec![exited(1, b"", b"boom")])));
	let suggester = stage.suggester(runner, mute());
	let mut out = Vec::new();
	let mut err = Vec::new();

	suggester
		.start(&recording(MBID), Some(SONG))
		.attach(&mut out, &mut err)
		.unwrap();

	let warned = text(err);
	assert!(warned.starts_with("no tag suggestion\n"), "{warned}");
	assert!(warned.contains("failed to download"), "{warned}");
	assert_eq!(text(out), "");
}

#[test]
fn a_job_whose_thread_stops_short_is_one_warning_once_attached() {
	let stage = Stage::new("job_thread_stops", Vec::new());
	let runner: Arc<dyn Run> = Arc::new(Script::new(Vec::new()));
	let mut suggester = stage.suggester(runner, mute());
	suggester.env = |_var| panic!("the client id cannot be read");
	let mut err = Vec::new();

	suggester
		.start(&recording(MBID), Some(SONG))
		.attach(&mut Vec::new(), &mut err)
		.unwrap();

	let warned = text(err);
	assert!(warned.starts_with("no tag suggestion\n"), "{warned}");
	assert!(
		warned.contains("the tag suggestion thread stopped before it finished"),
		"{warned}"
	);
}
