use std::{ffi::OsString, os::unix::process::ExitStatusExt as _, process::ExitStatus};

use console::strip_ansi_codes;
use listen_process::test_support::{Reply, Script};

use crate::{
	endpoint::Endpoint,
	r#match::{output::musicbrainz::musicbrainz, test_support::ran},
	world::test_support::Refusing,
};

const MBID: &str = "6a04afe4-cf2f-4052-a1e5-b6eea14eaefd";
const URL: &str = "https://music.youtube.com/watch?v=song";

fn argv(script: &Script) -> Vec<Vec<OsString>> {
	script
		.calls()
		.iter()
		.map(|call| {
			let mut argv = vec![call.program().to_owned()];
			argv.extend(call.argument_slice().iter().cloned());
			argv
		})
		.collect()
}

#[test]
fn the_edit_page_is_opened_filled_then_said() {
	let script = Script::new(vec![ran()]);
	let mut out = Vec::new();

	musicbrainz(&mut out, &script, "http://127.0.0.1:9", MBID, URL).unwrap();

	assert_eq!(
		argv(&script),
		[[
			OsString::from("xdg-open"),
			OsString::from(
				"http://127.0.0.1:9/recording/6a04afe4-cf2f-4052-a1e5-b6eea14eaefd/edit\
				?edit-recording.url.0.text=https%3A%2F%2Fmusic.youtube.com%2Fwatch%3Fv%3Dsong\
				&edit-recording.url.0.link_type_id=268\
				&edit-recording.edit_note=https%3A%2F%2Fmusic.youtube.com%2Fwatch%3Fv%3Dsong"
			),
		]]
	);
	assert_eq!(
		strip_ansi_codes(&String::from_utf8(out).unwrap()),
		"musicbrainz add free streaming relationship (pre-filled)\n"
	);
}

#[test]
fn the_real_edit_page_is_on_musicbrainz_org() {
	let script = Script::new(vec![ran()]);

	musicbrainz(
		&mut Vec::new(),
		&script,
		&Endpoint::real().musicbrainz_web,
		MBID,
		URL,
	)
	.unwrap();

	assert_eq!(
		script.calls()[0].argument_slice(),
		[OsString::from(
			"https://musicbrainz.org/recording/6a04afe4-cf2f-4052-a1e5-b6eea14eaefd/edit\
			?edit-recording.url.0.text=https%3A%2F%2Fmusic.youtube.com%2Fwatch%3Fv%3Dsong\
			&edit-recording.url.0.link_type_id=268\
			&edit-recording.edit_note=https%3A%2F%2Fmusic.youtube.com%2Fwatch%3Fv%3Dsong"
		)]
	);
}

#[test]
fn an_edit_page_that_cannot_open_says_nothing() {
	let script = Script::new(Vec::new());
	let mut out = Vec::new();

	let error = musicbrainz(&mut out, &script, "http://127.0.0.1:9", MBID, URL).unwrap_err();

	assert_eq!(error.to_string(), "failed to execute xdg-open");
	assert_eq!(out, Vec::<u8>::new());
}

#[test]
fn an_edit_page_xdg_open_refuses_says_nothing() {
	let script = Script::new(vec![Reply::Status(ExitStatus::from_raw(256))]);
	let mut out = Vec::new();

	let error = musicbrainz(&mut out, &script, "http://127.0.0.1:9", MBID, URL).unwrap_err();

	assert!(error.to_string().starts_with("xdg-open could not open "));
	assert_eq!(out, Vec::<u8>::new());
}

#[test]
fn a_refused_line_is_an_error() {
	let script = Script::new(vec![ran()]);

	assert_eq!(
		musicbrainz(&mut Refusing, &script, "http://127.0.0.1:9", MBID, URL)
			.unwrap_err()
			.to_string(),
		"refused"
	);
}
