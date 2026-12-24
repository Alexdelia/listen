use std::ffi::OsString;

use crate::r#match::{
	test_support::{
		Bench, EMPTY_DECLARATION, RECORDING_LINE, SONG_LINE, SOUNDCLOUD, entry_with, linked, play,
		printed, program, ran, recording_with, refused_on, stopped, undeclarable, youtube_music,
	},
	verify::watch,
};

#[test]
fn a_soundcloud_link_is_kept_and_declared() {
	let bench = Bench::new(vec![recording_with(&[linked(SOUNDCLOUD)])], Vec::new());

	let played = play("soundcloud", &bench, "", false);

	assert!(played.declared.unwrap());
	assert_eq!(
		played.out,
		format!("{RECORDING_LINE}soundcloud link already on musicbrainz\n")
	);
	assert_eq!(played.declaration, entry_with("?"));
	assert_eq!(played.program, Vec::<OsString>::new());
	assert_eq!(played.suggested, [Some(SOUNDCLOUD.to_owned())]);
}

#[test]
fn a_youtube_music_song_is_kept_without_opening_it() {
	let bench = Bench::new(
		vec![recording_with(&[youtube_music("song")])],
		vec![printed(SONG_LINE)],
	);

	let played = play("song_kept", &bench, "", false);

	assert!(played.declared.unwrap());
	assert_eq!(
		played.out,
		format!(
			"{RECORDING_LINE}Bad Apple!! - Ateam 3:59\n{url}\n",
			url = watch("song")
		)
	);
	assert_eq!(played.program, program(&["yt-dlp"]));
	assert_eq!(played.declaration, entry_with("?"));
	assert_eq!(played.suggested, [Some(watch("song"))]);
}

#[test]
fn a_youtube_music_song_recommended_is_opened_then_declared_with_the_q_typed() {
	let bench = Bench::new(
		vec![recording_with(&[youtube_music("song")])],
		vec![printed(SONG_LINE), ran()],
	);

	let played = play("song_recommended", &bench, "3\n", true);

	assert!(played.declared.unwrap());
	assert_eq!(played.program, program(&["yt-dlp", "xdg-open"]));
	assert_eq!(played.declaration, entry_with("3"));
	assert_eq!(played.suggested, [Some(watch("song"))]);
	assert_eq!(bench.suggested.ended(), ["attached"]);
}

#[test]
fn a_recommended_song_declined_at_the_q_prompt_drops_the_suggestion_it_started() {
	let bench = Bench::new(
		vec![recording_with(&[youtube_music("song")])],
		vec![printed(SONG_LINE), ran()],
	);

	let played = play("song_declined", &bench, "n\n", true);

	assert!(!played.declared.unwrap());
	assert_eq!(played.declaration, EMPTY_DECLARATION);
	assert_eq!(played.suggested, [Some(watch("song"))]);
	assert_eq!(bench.suggested.ended(), ["dropped"]);
}

#[test]
fn a_kept_soundcloud_link_recommended_and_declined_drops_the_suggestion_it_started() {
	let bench = Bench::new(vec![recording_with(&[linked(SOUNDCLOUD)])], Vec::new());

	let played = play("soundcloud_declined", &bench, "n\n", true);

	assert!(!played.declared.unwrap());
	assert_eq!(played.suggested, [Some(SOUNDCLOUD.to_owned())]);
	assert_eq!(bench.suggested.ended(), ["dropped"]);
}

#[test]
fn a_kept_link_line_refused_is_an_error() {
	let bench = Bench::new(vec![recording_with(&[linked(SOUNDCLOUD)])], Vec::new());

	assert_eq!(refused_on("already", &bench, ""), "refused");
}

#[test]
fn a_kept_link_that_cannot_be_declared_is_an_error() {
	let bench = Bench::new(vec![recording_with(&[linked(SOUNDCLOUD)])], Vec::new());

	undeclarable(&bench, "");
}

#[test]
fn a_youtube_music_link_yt_dlp_cannot_see_is_an_error() {
	let bench = Bench::new(vec![recording_with(&[youtube_music("song")])], Vec::new());

	assert_eq!(stopped(&bench, "", false), "failed to execute yt-dlp");
}

#[test]
fn a_kept_song_line_refused_is_an_error() {
	let bench = Bench::new(
		vec![recording_with(&[youtube_music("song")])],
		vec![printed(SONG_LINE)],
	);

	assert_eq!(refused_on("Ateam", &bench, ""), "refused");
}

#[test]
fn a_recommended_kept_song_that_cannot_open_is_an_error() {
	let bench = Bench::new(
		vec![recording_with(&[youtube_music("song")])],
		vec![printed(SONG_LINE)],
	);

	assert_eq!(stopped(&bench, "", true), "failed to execute xdg-open");
	assert_eq!(bench.suggested.ended(), ["dropped"]);
}
