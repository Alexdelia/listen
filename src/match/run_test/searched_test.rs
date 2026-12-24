use std::ffi::OsString;

use listen_agent::test_support::Answer;

use crate::{
	r#match::{
		test_support::{
			Bench, EMPTY_DECLARATION, MBID, RECORDING_LINE, SONG_LINE, declaration_in, entry_with,
			failed, failure, play, play_on, printed, program, ran, recording_with, refused_on,
			stopped, undeclarable, youtube_music,
		},
		verify::watch,
	},
	test_support::Scratch,
	world::test_support::mute,
};

#[test]
fn a_dead_link_is_searched_opened_confirmed_then_recorded() {
	let bench = Bench::new(
		vec![
			recording_with(&[youtube_music("dead")]),
			Answer::new(200, b"<html></html>"),
		],
		vec![
			failed("gone"),
			printed("song\n"),
			printed(SONG_LINE),
			ran(),
			ran(),
		],
	);

	let played = play("dead", &bench, "y\n", false);

	assert!(played.declared.unwrap());
	assert_eq!(
		played.out,
		format!(
			"{RECORDING_LINE}Bad Apple!! - Ateam 3:59\n{url}\nmusicbrainz add free streaming relationship (pre-filled)\n",
			url = watch("song")
		)
	);
	assert_eq!(
		played.program,
		program(&["yt-dlp", "yt-dlp", "yt-dlp", "xdg-open", "xdg-open"])
	);
	assert_eq!(played.suggested, [Some(watch("song"))]);
}

#[test]
fn no_link_is_searched_opened_confirmed_then_recorded() {
	let bench = Bench::new(
		vec![recording_with(&[])],
		vec![printed("song\n"), printed(SONG_LINE), ran(), ran()],
	);

	let played = play("no_link", &bench, "y\n", false);

	assert!(played.declared.unwrap());
	assert_eq!(
		played.program,
		program(&["yt-dlp", "yt-dlp", "xdg-open", "xdg-open"])
	);

	let opened = bench.script.calls();
	assert_eq!(opened[2].argument_slice(), [OsString::from(watch("song"))]);
	assert_eq!(opened[3].argument_slice().len(), 1);
	assert!(
		opened[3].argument_slice()[0]
			.to_str()
			.unwrap()
			.starts_with(&format!(
				"{web}/recording/{MBID}/edit?",
				web = bench.local.endpoint.musicbrainz_web
			))
	);

	assert_eq!(played.declaration, entry_with("?"));
	assert_eq!(played.suggested, [Some(watch("song"))]);
}

#[test]
fn a_declined_song_match_declares_nothing_and_drops_the_suggestion_it_started() {
	let bench = Bench::new(
		vec![recording_with(&[])],
		vec![printed("song\n"), printed(SONG_LINE), ran()],
	);

	let played = play("song_match_declined", &bench, "n\n", false);

	assert!(!played.declared.unwrap());
	assert_eq!(played.program, program(&["yt-dlp", "yt-dlp", "xdg-open"]));
	assert_eq!(played.declaration, EMPTY_DECLARATION);
	assert_eq!(played.suggested, [Some(watch("song"))]);
	assert_eq!(bench.suggested.ended(), ["dropped"]);
}

#[test]
fn a_declared_recording_declined_at_song_match_starts_nothing() {
	let bench = Bench::new(
		vec![recording_with(&[])],
		vec![printed("song\n"), printed(SONG_LINE), ran()],
	);

	let played = play_on(
		"declared_song_match_declined",
		&bench,
		"n\n",
		false,
		&entry_with("2"),
	);

	assert!(!played.declared.unwrap());
	assert_eq!(played.suggested, Vec::<Option<String>>::new());
	assert_eq!(bench.suggested.ended(), Vec::<&str>::new());
}

#[test]
fn a_search_that_fails_is_an_error() {
	let bench = Bench::new(vec![recording_with(&[])], vec![failed("boom")]);

	assert_eq!(
		stopped(&bench, "", false),
		"yt-dlp failed to search Bad Apple!!\nboom"
	);
}

#[test]
fn a_searched_song_line_refused_is_an_error() {
	let bench = Bench::new(
		vec![recording_with(&[])],
		vec![printed("song\n"), printed(SONG_LINE)],
	);

	assert_eq!(refused_on("Ateam", &bench, ""), "refused");
}

#[test]
fn a_searched_song_that_cannot_open_is_an_error() {
	let bench = Bench::new(
		vec![recording_with(&[])],
		vec![printed("song\n"), printed(SONG_LINE)],
	);

	assert_eq!(stopped(&bench, "", false), "failed to execute xdg-open");
}

#[test]
fn a_song_match_asked_off_a_terminal_is_an_error() {
	let bench = Bench::new(
		vec![recording_with(&[])],
		vec![printed("song\n"), printed(SONG_LINE), ran()],
	);
	let scratch = Scratch::new("song_match_mute");

	let error = failure(
		&bench,
		&declaration_in(&scratch),
		&mut Vec::new(),
		&mute(),
		false,
	);

	assert_eq!(error, "cannot read stdin");
}

#[test]
fn a_searched_song_that_cannot_be_recorded_is_an_error() {
	let bench = Bench::new(
		vec![recording_with(&[])],
		vec![printed("song\n"), printed(SONG_LINE), ran()],
	);

	assert_eq!(stopped(&bench, "y\n", false), "failed to execute xdg-open");
}

#[test]
fn a_searched_song_that_cannot_be_declared_is_an_error() {
	let bench = Bench::new(
		vec![recording_with(&[])],
		vec![printed("song\n"), printed(SONG_LINE), ran(), ran()],
	);

	undeclarable(&bench, "y\n");
}
