use listen_process::{Call, test_support::Script};

use crate::r#match::{
	test_support::{SONG_LINE, failed, printed},
	verify::{Info, verify, watch},
};

fn verified(script: &Script) -> Option<Info> {
	verify(script, "abc").expect("yt-dlp runs")
}

#[test]
fn a_watch_url_is_on_youtube_music() {
	assert_eq!(watch("abc"), "https://music.youtube.com/watch?v=abc");
}

#[test]
fn a_song_line_reads_as_a_song() {
	let info = verified(&Script::new(vec![printed(SONG_LINE)])).expect("a printed line");

	assert!(info.is_song());
	assert_eq!(info.track.as_deref(), Some("Bad Apple!!"));
	assert_eq!(info.artist.as_deref(), Some("Ateam"));
	assert_eq!(info.duration, Some(239));
	assert_eq!(info.media_type.as_deref(), Some("song"));
}

#[test]
fn absent_fields_read_as_a_video() {
	let info = verified(&Script::new(vec![printed("a clip\tNA\tNA\tvideo\tNA\n")]))
		.expect("a printed line");

	assert!(!info.is_song());
	assert_eq!(info.track.as_deref(), Some("a clip"));
	assert_eq!(info.artist, None);
	assert_eq!(info.duration, None);
	assert_eq!(info.media_type.as_deref(), Some("video"));
}

#[test]
fn a_line_cut_short_leaves_the_rest_absent() {
	let info = verified(&Script::new(vec![printed(" \n")])).expect("a printed line");

	assert_eq!(info.track, None);
	assert_eq!(info.artist, None);
	assert_eq!(info.duration, None);
	assert_eq!(info.media_type, None);
}

#[test]
fn a_failing_yt_dlp_finds_nothing() {
	assert!(verified(&Script::new(vec![failed("gone")])).is_none());
}

#[test]
fn an_empty_print_finds_nothing() {
	assert!(verified(&Script::new(vec![printed("")])).is_none());
}

#[test]
fn a_yt_dlp_that_cannot_run_is_an_error() {
	let error = verify(&Script::new(Vec::new()), "abc")
		.err()
		.expect("no reply is an error");

	assert_eq!(error.to_string(), "failed to execute yt-dlp");
}

#[test]
fn yt_dlp_is_asked_to_print_the_fields_without_downloading() {
	let script = Script::new(vec![printed(SONG_LINE)]);

	drop(verified(&script));

	assert_eq!(
		script.calls(),
		[Call::new("yt-dlp").argument_list([
			"--skip-download",
			"--no-warnings",
			"--print",
			"%(track,title)s\t%(artist)s\t%(duration)s\t%(media_type)s\t%(album)s",
			"https://music.youtube.com/watch?v=abc",
		])]
	);
}
