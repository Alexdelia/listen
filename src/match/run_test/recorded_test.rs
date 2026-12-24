use listen_agent::test_support::Answer;

use crate::r#match::{
	test_support::{
		Bench, EMPTY_DECLARATION, RECORDING_LINE, SONG_LINE, entry_with, failed, play, printed,
		program, ran, recording_with, refused_on, stopped, youtube_music,
	},
	verify::watch,
};

const VIDEO_LINE: &str = "Bad Apple!! (PV)\tNA\tNA\tvideo\tNA\n";

fn page_naming(id: &str) -> Answer {
	Answer::new(
		200,
		format!("<link rel=\"canonical\" href=\"https://music.youtube.com/watch?v={id}\">")
			.as_bytes(),
	)
}

#[test]
fn a_replacement_recommended_and_declined_drops_the_suggestion_it_started() {
	let bench = Bench::new(
		vec![
			recording_with(&[youtube_music("dead")]),
			page_naming("alive"),
		],
		vec![failed("gone"), printed(SONG_LINE), ran()],
	);

	let played = play("replacement_declined", &bench, "n\n", true);

	assert!(!played.declared.unwrap());
	assert_eq!(played.suggested, [Some(watch("alive"))]);
	assert_eq!(bench.suggested.ended(), ["dropped"]);
}

#[test]
fn an_upgrade_recommended_and_declined_drops_the_suggestion_it_started() {
	let bench = Bench::new(
		vec![recording_with(&[youtube_music("clip")])],
		vec![
			printed(VIDEO_LINE),
			printed("song\n"),
			printed(SONG_LINE),
			ran(),
		],
	);

	let played = play("upgrade_declined", &bench, "n\n", true);

	assert!(!played.declared.unwrap());
	assert_eq!(played.suggested, [Some(watch("song"))]);
	assert_eq!(bench.suggested.ended(), ["dropped"]);
}

#[test]
fn a_replacement_id_is_recorded_on_musicbrainz_then_declared() {
	let bench = Bench::new(
		vec![
			recording_with(&[youtube_music("dead")]),
			page_naming("alive"),
		],
		vec![failed("gone"), printed(SONG_LINE), ran()],
	);

	let played = play("replacement", &bench, "", false);

	assert!(played.declared.unwrap());
	assert_eq!(
		played.out,
		format!(
			"{RECORDING_LINE}Bad Apple!! - Ateam 3:59\n{url}\nmusicbrainz add free streaming relationship (pre-filled)\n",
			url = watch("alive")
		)
	);
	assert_eq!(played.program, program(&["yt-dlp", "yt-dlp", "xdg-open"]));
	assert_eq!(played.declaration, entry_with("?"));
	assert_eq!(played.suggested, [Some(watch("alive"))]);
}

#[test]
fn a_video_link_is_upgraded_through_a_search() {
	let bench = Bench::new(
		vec![recording_with(&[youtube_music("clip")])],
		vec![
			printed(VIDEO_LINE),
			printed("song\n"),
			printed(SONG_LINE),
			ran(),
		],
	);

	let played = play("video", &bench, "", false);

	assert!(played.declared.unwrap());
	assert_eq!(
		played.program,
		program(&["yt-dlp", "yt-dlp", "yt-dlp", "xdg-open"])
	);
	assert_eq!(played.declaration, entry_with("?"));
	assert_eq!(played.suggested, [Some(watch("song"))]);
}

#[test]
fn a_replacement_line_refused_is_an_error() {
	let bench = Bench::new(
		vec![
			recording_with(&[youtube_music("dead")]),
			page_naming("alive"),
		],
		vec![failed("gone"), printed(SONG_LINE)],
	);

	assert_eq!(refused_on("Ateam", &bench, ""), "refused");
}

#[test]
fn a_replacement_that_cannot_be_recorded_is_an_error() {
	let bench = Bench::new(
		vec![
			recording_with(&[youtube_music("dead")]),
			page_naming("alive"),
		],
		vec![failed("gone"), printed(SONG_LINE)],
	);

	assert_eq!(stopped(&bench, "", false), "failed to execute xdg-open");
}

#[test]
fn a_replacement_that_cannot_be_recorded_declares_nothing() {
	let bench = Bench::new(
		vec![
			recording_with(&[youtube_music("dead")]),
			page_naming("alive"),
		],
		vec![failed("gone"), printed(SONG_LINE)],
	);

	let played = play("replacement_unrecorded", &bench, "", false);

	assert_eq!(
		played.declared.unwrap_err().to_string(),
		"failed to execute xdg-open"
	);
	assert_eq!(played.declaration, EMPTY_DECLARATION);
}

#[test]
fn an_upgrade_that_cannot_be_recorded_is_an_error() {
	let bench = Bench::new(
		vec![recording_with(&[youtube_music("clip")])],
		vec![printed(VIDEO_LINE), printed("song\n"), printed(SONG_LINE)],
	);

	assert_eq!(stopped(&bench, "", false), "failed to execute xdg-open");
}
