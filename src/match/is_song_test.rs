use listen_process::test_support::Script;

use crate::r#match::{
	is_song,
	test_support::{SONG_LINE, failed, printed},
};

const WATCH: &str = "https://music.youtube.com/watch?v=abc";

#[test]
fn a_url_off_youtube_music_is_no_song_without_running_anything() {
	let script = Script::new(Vec::new());

	assert!(!is_song(&script, "https://soundcloud.com/a/b"));
	assert_eq!(script.calls(), []);
}

#[test]
fn a_youtube_music_song_is_a_song() {
	assert!(is_song(&Script::new(vec![printed(SONG_LINE)]), WATCH));
}

#[test]
fn a_youtube_music_video_is_no_song() {
	assert!(!is_song(
		&Script::new(vec![printed("a clip\tNA\tNA\tvideo\tNA\n")]),
		WATCH
	));
}

#[test]
fn a_failing_yt_dlp_is_no_song() {
	assert!(!is_song(&Script::new(vec![failed("gone")]), WATCH));
}

#[test]
fn a_yt_dlp_that_cannot_run_is_no_song() {
	assert!(!is_song(&Script::new(Vec::new()), WATCH));
}
