use std::{fs, sync::Arc};

use async_std::{channel, task::block_on};
use listen_agent::test_support::Answer;
use listen_cache::text;
use listen_process::test_support::Script;
use miette::miette;
use musicbrainz_rs::entity::recording::Recording;
use serde_json::{Value, json};

use crate::{
	declaration::Source,
	endpoint::test_support::Local,
	library::recording::path_in,
	music_brainz::client,
	sync::{
		fetch::{Fetching, fetch},
		test_support::{exited, fetching, source},
	},
	test_support::Scratch,
};

const SONG: &str = "https://music.youtube.com/watch?v=song";
const VIDEO: &str = "https://music.youtube.com/watch?v=video";
const PLAIN: &str = "https://www.youtube.com/watch?v=plain";

type Sent = (String, Result<(), String>);

fn streaming(resource: &str) -> Value {
	json!({
		"type": "streaming",
		"type-id": "id",
		"direction": "forward",
		"url": {"id": "u", "resource": resource},
	})
}

fn recording_json(relation_list: Option<Value>) -> Value {
	let mut recording = json!({"id": "r", "title": "a title"});
	if let Some(relation) = relation_list {
		recording["relations"] = relation;
	}

	recording
}

fn answer(recording: &Value) -> Answer {
	Answer::new(200, recording.to_string().as_bytes())
}

fn carrying(url_list: &[&str]) -> Value {
	recording_json(Some(Value::Array(
		url_list.iter().map(|url| streaming(url)).collect(),
	)))
}

fn planted(fetching: &Fetching, each: Source) {
	fs::write(path_in(&fetching.recording_dir, each), []).expect("the download lands");
}

fn fetched(local: &Local, sync: &[Source], fetching: Fetching) -> Vec<Sent> {
	let (tx, rx) = channel::unbounded();

	block_on(fetch(
		sync,
		&client(&local.endpoint, &local.agent, &local.limiter),
		Arc::new(fetching),
		tx,
	));

	let mut sent = Vec::new();
	while let Ok(status) = rx.try_recv() {
		sent.push((
			format!("{:?}", status.action),
			status.status.map_err(|error| error.to_string()),
		));
	}

	sent
}

fn ok(action: &str) -> Sent {
	(action.to_owned(), Ok(()))
}

fn called(script: &Script) -> Vec<(String, String)> {
	script
		.calls()
		.iter()
		.map(|call| {
			(
				call.program().to_string_lossy().into_owned(),
				call.argument_slice()
					.last()
					.map_or_else(String::new, |last| last.to_string_lossy().into_owned()),
			)
		})
		.collect()
}

#[test]
fn a_recording_musicbrainz_refuses_is_reported_and_skipped() {
	let local = Local::in_turn(vec![
		Answer::new(404, br#"{"error":"Not Found"}"#),
		answer(&carrying(&[SONG])),
	]);
	let scratch = Scratch::new("fetch_refused");
	let script = Arc::new(Script::new(vec![exited(0, b"")]));
	let fetching = fetching(&scratch, &script, false);
	planted(&fetching, source(2));

	let sent = fetched(&local, &[source(1), source(2)], fetching);

	assert_eq!(sent.len(), 4);
	assert_eq!(sent[0].0, "FetchMusicBrainz");
	assert!(
		sent[0]
			.1
			.as_ref()
			.expect_err("the refusal is reported")
			.starts_with(&format!("failed to fetch {}\n", source(1)))
	);
	assert_eq!(
		sent[1..],
		[
			ok("FetchMusicBrainz"),
			ok("FetchStreaming"),
			ok("AddMetadata")
		]
	);
	assert_eq!(called(&script), [(String::from("yt-dlp"), SONG.to_owned())]);
}

#[test]
fn a_prefetched_file_is_adopted_without_download() {
	let local = Local::in_turn(vec![answer(&carrying(&[SONG]))]);
	let scratch = Scratch::new("fetch_adopted");
	let script = Arc::new(Script::new(vec![]));
	let prefetch = scratch.path().join("cache").join("prefetch");
	fs::create_dir_all(&prefetch).expect("the prefetch dir is created");
	fs::write(prefetch.join(format!("{}.mp3", source(1))), b"audio").expect("prefetched");
	fs::write(prefetch.join(format!("{}.url", source(1))), SONG).expect("its url");
	let fetching = fetching(&scratch, &script, false);
	let target = path_in(&fetching.recording_dir, source(1));

	let sent = fetched(&local, &[source(1)], fetching);

	assert_eq!(
		sent,
		[
			ok("FetchMusicBrainz"),
			ok("FetchStreaming"),
			ok("AddMetadata")
		]
	);
	assert_eq!(script.calls(), Vec::new());
	assert!(target.exists());
}

#[test]
fn a_recording_without_relations_is_reported() {
	let local = Local::in_turn(vec![answer(&recording_json(None))]);
	let scratch = Scratch::new("fetch_no_relation");
	let script = Arc::new(Script::new(vec![]));

	let sent = fetched(&local, &[source(1)], fetching(&scratch, &script, true));

	assert_eq!(
		sent,
		[
			ok("FetchMusicBrainz"),
			(
				String::from("FetchStreaming"),
				Err(format!("no relations for {} (a title)", source(1)))
			)
		]
	);
}

#[test]
fn a_recording_without_streaming_url_is_reported() {
	let unknown = carrying(&["https://a.test/unknown"]);
	let relation_list = serde_json::from_value::<Recording>(unknown.clone())
		.expect("a recording")
		.relations
		.expect("its relations");
	let local = Local::in_turn(vec![answer(&unknown)]);
	let scratch = Scratch::new("fetch_no_streaming");
	let script = Arc::new(Script::new(vec![]));

	let sent = fetched(&local, &[source(1)], fetching(&scratch, &script, true));

	assert_eq!(
		sent,
		[
			ok("FetchMusicBrainz"),
			(
				String::from("FetchStreaming"),
				Err(format!(
					"no streaming urls for {} (a title)\n{relation_list:#?}",
					source(1)
				))
			)
		]
	);
}

#[test]
fn the_first_url_that_downloads_wins_in_download_order() {
	let local = Local::in_turn(vec![answer(&carrying(&[PLAIN, VIDEO, SONG]))]);
	let scratch = Scratch::new("fetch_order");
	let script = Arc::new(Script::new(vec![exited(1, b"refused"), exited(0, b"")]));
	let fetching = fetching(&scratch, &script, false);
	planted(&fetching, source(1));

	let sent = fetched(&local, &[source(1)], fetching);

	assert_eq!(
		sent,
		[
			ok("FetchMusicBrainz"),
			ok("FetchStreaming"),
			ok("AddMetadata")
		]
	);
	assert_eq!(
		called(&script),
		[
			(String::from("yt-dlp"), SONG.to_owned()),
			(String::from("yt-dlp"), VIDEO.to_owned())
		]
	);
}

#[test]
fn every_url_failing_reports_the_last_error_with_the_adopt_failure() {
	let local = Local::in_turn(vec![answer(&carrying(&[SONG, PLAIN]))]);
	let scratch = Scratch::new("fetch_all_failing");
	let script = Arc::new(Script::new(vec![exited(1, b"first"), exited(1, b"second")]));
	let fetching = Fetching {
		cache_root: Err(miette!("no cache")),
		..fetching(&scratch, &script, true)
	};
	let (tx, rx) = channel::unbounded();

	block_on(fetch(
		&[source(1)],
		&client(&local.endpoint, &local.agent, &local.limiter),
		Arc::new(fetching),
		tx,
	));

	rx.try_recv()
		.expect("musicbrainz")
		.status
		.expect("the recording is fetched");
	let streaming = rx.try_recv().expect("streaming");
	let error = streaming.status.expect_err("every url failed");
	assert_eq!(
		error.to_string(),
		format!(
			"failed to download {} (a title)\nfailed to adopt the prefetched file\n{:?}",
			source(1),
			miette!("no cache")
		)
	);
	assert_eq!(
		error.chain().nth(1).map(ToString::to_string),
		Some(format!("failed to download {PLAIN}\nsecond"))
	);
	assert_eq!(rx.len(), 0);
}

#[test]
fn a_prefetch_that_cannot_be_adopted_is_said_beside_the_download_error() {
	let local = Local::in_turn(vec![answer(&carrying(&[SONG]))]);
	let scratch = Scratch::new("fetch_unadopted");
	let script = Arc::new(Script::new(vec![exited(1, b"refused")]));
	let prefetch = scratch.path().join("cache").join("prefetch");
	let origin = prefetch.join(format!("{}.url", source(1)));
	fs::create_dir_all(&origin).expect("a dir stands in for the origin");
	fs::write(prefetch.join(format!("{}.mp3", source(1))), b"audio").expect("prefetched");
	let unread = text::read(&origin).expect_err("a dir is no origin");

	let sent = fetched(&local, &[source(1)], fetching(&scratch, &script, false));

	assert_eq!(
		sent,
		[
			ok("FetchMusicBrainz"),
			(
				String::from("FetchStreaming"),
				Err(format!(
					"failed to download {} (a title)\nfailed to adopt the prefetched file\n{unread:?}",
					source(1)
				))
			)
		]
	);
}

#[test]
fn metadata_then_gain_follow_a_download() {
	let local = Local::in_turn(vec![answer(&carrying(&[SONG]))]);
	let scratch = Scratch::new("fetch_gained");
	let script = Arc::new(Script::new(vec![exited(0, b""), exited(0, b"")]));
	let fetching = fetching(&scratch, &script, true);
	planted(&fetching, source(1));

	let sent = fetched(&local, &[source(1)], fetching);

	assert_eq!(
		sent,
		[
			ok("FetchMusicBrainz"),
			ok("FetchStreaming"),
			ok("AddMetadata"),
			ok("AddGain")
		]
	);
	assert_eq!(
		called(&script)
			.into_iter()
			.map(|(program, _)| program)
			.collect::<Vec<_>>(),
		["yt-dlp", "rsgain"]
	);
}

#[test]
fn gain_is_skipped_when_not_ready() {
	let local = Local::in_turn(vec![answer(&carrying(&[SONG]))]);
	let scratch = Scratch::new("fetch_ungained");
	let script = Arc::new(Script::new(vec![exited(0, b"")]));
	let fetching = fetching(&scratch, &script, false);
	planted(&fetching, source(1));

	let sent = fetched(&local, &[source(1)], fetching);

	assert_eq!(
		sent,
		[
			ok("FetchMusicBrainz"),
			ok("FetchStreaming"),
			ok("AddMetadata")
		]
	);
	assert_eq!(called(&script).len(), 1);
}
