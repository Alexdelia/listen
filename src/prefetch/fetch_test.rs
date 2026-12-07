use std::{
	fs,
	os::unix::process::ExitStatusExt as _,
	process::{ExitStatus, Output},
};

use listen_cache::text;
use listen_process::test_support::{Reply, Script};
use miette::miette;
use uuid::Uuid;

use crate::{
	declaration::Source,
	prefetch::{Prefetch, test_support::scratch},
	streaming_source::test_support::OutputWriting,
};

const URL: &str = "https://music.youtube.com/watch?v=settled";
const BEFORE: &str = "https://music.youtube.com/watch?v=before";
const UNSUPPORTED: &str = "https://unsupported.example/track";

fn prefetched(prefetch: &Prefetch, source: Source, url: &str) {
	let complete = prefetch.complete(source);
	listen_cache::prepare(&complete).unwrap();
	fs::write(&complete, b"mp3").unwrap();
	text::write(&prefetch.origin(source), url).unwrap();
}

fn exited(code: i32, stderr: &[u8]) -> Reply {
	Reply::Output(Output {
		status: ExitStatus::from_raw(code << 8),
		stdout: Vec::new(),
		stderr: stderr.to_vec(),
	})
}

fn downloading() -> OutputWriting {
	OutputWriting(Script::new(vec![exited(0, b"")]))
}

fn client_id() -> impl Fn() -> miette::Result<String> {
	|| Ok(String::from("id"))
}

#[test]
fn a_recording_already_prefetched_from_the_same_url_is_handed_back_without_downloading() {
	let prefetch = scratch("fetch_reuse");
	prefetched(&prefetch, Uuid::nil(), URL);
	let complete = prefetch.complete(Uuid::nil());
	let script = Script::new(Vec::new());

	assert_eq!(
		prefetch
			.fetch(Uuid::nil(), URL, &script, &client_id())
			.unwrap(),
		complete
	);
	assert_eq!(script.calls(), Vec::new());
	drop(fs::remove_dir_all(&prefetch.dir));
}

#[test]
fn a_recording_prefetched_from_another_url_is_downloaded_again_under_the_new_url() {
	let prefetch = scratch("fetch_other_url");
	prefetched(&prefetch, Uuid::nil(), BEFORE);
	let complete = prefetch.complete(Uuid::nil());
	let runner = downloading();

	let fetched = prefetch
		.fetch(Uuid::nil(), URL, &runner, &client_id())
		.unwrap();

	assert_eq!(fetched, complete);
	assert_eq!(fs::read(&complete).unwrap(), Vec::<u8>::new());
	assert_eq!(
		text::read(&prefetch.origin(Uuid::nil()))
			.unwrap()
			.as_deref(),
		Some(URL)
	);
	assert!(!prefetch.partial(Uuid::nil()).exists());
	assert_eq!(runner.0.calls()[0].program(), "yt-dlp");
	drop(fs::remove_dir_all(&prefetch.dir));
}

#[test]
fn a_recording_prefetched_without_its_url_is_downloaded_again() {
	let prefetch = scratch("fetch_no_origin");
	prefetched(&prefetch, Uuid::nil(), URL);
	fs::remove_file(prefetch.origin(Uuid::nil())).unwrap();
	let runner = downloading();

	let fetched = prefetch
		.fetch(Uuid::nil(), URL, &runner, &client_id())
		.unwrap();

	assert_eq!(fetched, prefetch.complete(Uuid::nil()));
	assert_eq!(runner.0.calls().len(), 1);
	drop(fs::remove_dir_all(&prefetch.dir));
}

#[test]
fn a_partial_download_left_behind_is_replaced() {
	let prefetch = scratch("fetch_stale_partial");
	let partial = prefetch.partial(Uuid::nil());
	listen_cache::prepare(&partial).unwrap();
	fs::write(&partial, b"half").unwrap();

	let fetched = prefetch
		.fetch(Uuid::nil(), URL, &downloading(), &client_id())
		.unwrap();

	assert_eq!(fs::read(fetched).unwrap(), Vec::<u8>::new());
	drop(fs::remove_dir_all(&prefetch.dir));
}

#[test]
fn a_url_no_streaming_source_serves_is_not_prefetched() {
	let prefetch = scratch("fetch_unsupported");
	let script = Script::new(Vec::new());

	let error = prefetch
		.fetch(Uuid::nil(), UNSUPPORTED, &script, &client_id())
		.unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot prefetch {UNSUPPORTED}: unsupported streaming source")
	);
	assert_eq!(script.calls(), Vec::new());
}

#[test]
fn a_failed_download_is_an_error_and_leaves_the_earlier_url_standing() {
	let prefetch = scratch("fetch_failed");
	prefetched(&prefetch, Uuid::nil(), BEFORE);

	let error = prefetch
		.fetch(
			Uuid::nil(),
			URL,
			&Script::new(vec![exited(1, b"gone")]),
			&client_id(),
		)
		.unwrap_err();

	assert_eq!(error.to_string(), format!("failed to download {URL}\ngone"));
	assert_eq!(
		text::read(&prefetch.origin(Uuid::nil()))
			.unwrap()
			.as_deref(),
		Some(BEFORE)
	);
	drop(fs::remove_dir_all(&prefetch.dir));
}

#[test]
fn a_soundcloud_url_without_a_readable_client_id_is_not_downloaded() {
	let prefetch = scratch("fetch_client_id");
	let unread = || Err(miette!("no client id"));
	let script = Script::new(Vec::new());

	let error = prefetch
		.fetch(
			Uuid::nil(),
			"https://soundcloud.com/artist/track",
			&script,
			&unread,
		)
		.unwrap_err();

	assert_eq!(error.to_string(), "no client id");
	assert_eq!(script.calls(), Vec::new());
	drop(fs::remove_dir_all(&prefetch.dir));
}

#[test]
fn an_unreadable_origin_is_an_error() {
	let prefetch = scratch("fetch_unreadable_origin");
	prefetched(&prefetch, Uuid::nil(), URL);
	let origin = prefetch.origin(Uuid::nil());
	fs::remove_file(&origin).unwrap();
	fs::create_dir_all(&origin).unwrap();

	let error = prefetch
		.fetch(Uuid::nil(), URL, &Script::new(Vec::new()), &client_id())
		.unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot read {}", origin.display())
	);
	drop(fs::remove_dir_all(&prefetch.dir));
}

#[test]
fn a_partial_dir_that_cannot_be_made_is_an_error() {
	let prefetch = scratch("fetch_no_partial_dir");
	let partial = prefetch.partial(Uuid::nil());
	let partial_dir = partial.parent().unwrap();
	listen_cache::prepare(partial_dir).unwrap();
	fs::write(partial_dir, b"in the way").unwrap();

	let error = prefetch
		.fetch(Uuid::nil(), URL, &Script::new(Vec::new()), &client_id())
		.unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot create {}", partial_dir.display())
	);
	drop(fs::remove_dir_all(&prefetch.dir));
}

#[test]
fn a_partial_that_cannot_be_removed_is_an_error() {
	let prefetch = scratch("fetch_stuck_partial");
	let partial = prefetch.partial(Uuid::nil());
	fs::create_dir_all(partial.join("stuck")).unwrap();

	let error = prefetch
		.fetch(Uuid::nil(), URL, &Script::new(Vec::new()), &client_id())
		.unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot remove {}", partial.display())
	);
	drop(fs::remove_dir_all(&prefetch.dir));
}

#[test]
fn an_earlier_url_that_cannot_be_removed_is_an_error() {
	let prefetch = scratch("fetch_stuck_origin");
	let origin = prefetch.origin(Uuid::nil());
	fs::create_dir_all(origin.join("stuck")).unwrap();

	let error = prefetch
		.fetch(Uuid::nil(), URL, &downloading(), &client_id())
		.unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot remove {}", origin.display())
	);
	drop(fs::remove_dir_all(&prefetch.dir));
}

#[test]
fn a_download_that_cannot_be_moved_into_place_is_an_error() {
	let prefetch = scratch("fetch_unmovable");
	let complete = prefetch.complete(Uuid::nil());
	fs::create_dir_all(complete.join("stuck")).unwrap();

	let error = prefetch
		.fetch(Uuid::nil(), URL, &downloading(), &client_id())
		.unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot move into {}", complete.display())
	);
	drop(fs::remove_dir_all(&prefetch.dir));
}
