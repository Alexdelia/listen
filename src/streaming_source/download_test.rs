use std::{
	env, fs,
	os::unix::process::ExitStatusExt as _,
	path::{Path, PathBuf},
	process::{self, ExitStatus, Output},
};

use listen_process::{
	Stream,
	test_support::{Reply, Script},
};

use crate::streaming_source::StreamingSource;

const UNREAD: &str = "no client id was read";
const URL: &str = "https://www.youtube.com/watch?v=abc";

struct Planted(PathBuf);

impl Planted {
	fn new(name: &str, plant: bool) -> Self {
		let dir = env::temp_dir().join(format!(
			"declarative_listen_download_{name}_{pid}",
			pid = process::id()
		));
		drop(fs::remove_dir_all(&dir));
		fs::create_dir_all(&dir).expect("the dir is created");
		let path = dir.join("song.mp3");
		if plant {
			fs::write(&path, "audio").expect("the file is planted");
		}

		Self(path)
	}
}

impl Drop for Planted {
	fn drop(&mut self) {
		drop(fs::remove_dir_all(
			self.0.parent().expect("the file has a dir"),
		));
	}
}

fn unread() -> miette::Result<String> {
	Err(miette::miette!(UNREAD))
}

fn exiting(status: i32, stderr: &[u8]) -> Script {
	Script::new(vec![Reply::Output(Output {
		status: ExitStatus::from_raw(status),
		stdout: Vec::new(),
		stderr: stderr.to_vec(),
	})])
}

#[test]
fn a_youtube_url_is_downloaded_through_yt_dlp_with_both_streams_piped() {
	let planted = Planted::new("youtube", true);
	let script = exiting(0, b"");

	StreamingSource::YouTube
		.download(&script, unread(), URL, &planted.0)
		.expect("the download is made");

	let [call] = script.calls().try_into().expect("one call is made");
	assert_eq!(call.program(), "yt-dlp");
	assert_eq!(call.stdout_stream(), Some(Stream::Piped));
	assert_eq!(call.stderr_stream(), Some(Stream::Piped));
	assert_eq!(call.argument_slice().last().expect("an url"), URL);
}

#[test]
fn a_bandcamp_url_is_downloaded_through_yt_dlp_too() {
	let planted = Planted::new("bandcamp", true);
	let script = exiting(0, b"");

	StreamingSource::Bandcamp
		.download(&script, unread(), URL, &planted.0)
		.expect("the download is made");

	assert_eq!(script.calls()[0].program(), "yt-dlp");
}

#[test]
fn a_download_that_leaves_no_file_behind_says_where_it_looked() {
	let planted = Planted::new("missing", false);

	let error = StreamingSource::YouTubeMusic
		.download(&exiting(0, b""), unread(), URL, &planted.0)
		.expect_err("a missing file is an error");

	assert_eq!(
		error.to_string(),
		format!(
			"yt-dlp exited successfully without downloading {URL} to {}",
			planted.0.display()
		)
	);
}

#[test]
fn a_download_that_fails_says_what_the_program_wrote_to_stderr() {
	let planted = Planted::new("failing", false);

	let error = StreamingSource::YouTube
		.download(&exiting(256, b"boom"), unread(), URL, &planted.0)
		.expect_err("a failing exit is an error");

	assert_eq!(error.to_string(), format!("failed to download {URL}\nboom"));
}

#[test]
fn a_soundcloud_url_is_downloaded_through_scdl_with_the_client_id_it_was_given() {
	let planted = Planted::new("soundcloud", true);
	let script = exiting(0, b"");

	StreamingSource::SoundCloud
		.download(&script, Ok(String::from("cid")), URL, &planted.0)
		.expect("the download is made");

	let [call] = script.calls().try_into().expect("one call is made");
	assert_eq!(call.program(), "scdl");
	assert!(call.argument_slice().contains(&"cid".into()));
}

#[test]
fn a_soundcloud_download_without_a_client_id_fails_with_the_error_it_was_given() {
	let planted = Planted::new("soundcloud_unread", true);
	let script = exiting(0, b"");

	let error = StreamingSource::SoundCloud
		.download(&script, unread(), URL, &planted.0)
		.expect_err("a missing client id is an error");

	assert_eq!(error.to_string(), UNREAD);
	assert_eq!(script.calls(), Vec::new());
}

#[test]
fn a_soundcloud_download_to_a_path_with_no_parent_folder_is_an_error_before_any_call() {
	let script = exiting(0, b"");

	let downloaded =
		StreamingSource::SoundCloud.download(&script, Ok(String::from("cid")), URL, Path::new("/"));

	assert!(downloaded.is_err());
	assert_eq!(script.calls(), Vec::new());
}

#[test]
fn a_call_is_never_made_without_the_program_a_source_names() {
	let planted = Planted::new("exhausted", false);

	let error = StreamingSource::YouTube
		.download(&Script::new(Vec::new()), unread(), URL, &planted.0)
		.expect_err("an exhausted script is an error");

	assert_eq!(error.to_string(), "failed to execute yt-dlp");
}
