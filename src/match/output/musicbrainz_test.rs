use std::ffi::OsString;

use console::strip_ansi_codes;
use listen_process::test_support::Script;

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
fn the_url_is_copied_then_the_edit_page_opened_then_said() {
	let script = Script::new(vec![ran(), ran()]);
	let mut out = Vec::new();

	musicbrainz(&mut out, &script, "http://127.0.0.1:9", MBID, URL).unwrap();

	assert_eq!(
		argv(&script),
		[
			vec![OsString::from("wl-copy"), OsString::from(URL)],
			vec![
				OsString::from("xdg-open"),
				OsString::from(format!("http://127.0.0.1:9/recording/{MBID}/edit"))
			],
		]
	);
	assert_eq!(
		strip_ansi_codes(&String::from_utf8(out).unwrap()),
		"musicbrainz add free streaming relationship (copied)\n"
	);
}

#[test]
fn the_real_edit_page_is_on_musicbrainz_org() {
	let script = Script::new(vec![ran(), ran()]);

	musicbrainz(
		&mut Vec::new(),
		&script,
		&Endpoint::real().musicbrainz_web,
		MBID,
		URL,
	)
	.unwrap();

	assert_eq!(
		script.calls()[1].argument_slice(),
		[OsString::from(format!(
			"https://musicbrainz.org/recording/{MBID}/edit"
		))]
	);
}

#[test]
fn a_clipboard_that_cannot_run_opens_nothing() {
	let script = Script::new(Vec::new());

	let error = musicbrainz(&mut Vec::new(), &script, "http://127.0.0.1:9", MBID, URL).unwrap_err();

	assert_eq!(error.to_string(), "failed to execute wl-copy");
	assert_eq!(script.calls().len(), 1);
}

#[test]
fn an_edit_page_that_cannot_open_says_nothing() {
	let script = Script::new(vec![ran()]);
	let mut out = Vec::new();

	let error = musicbrainz(&mut out, &script, "http://127.0.0.1:9", MBID, URL).unwrap_err();

	assert_eq!(error.to_string(), "failed to execute xdg-open");
	assert_eq!(out, Vec::<u8>::new());
}

#[test]
fn a_refused_line_is_an_error() {
	let script = Script::new(vec![ran(), ran()]);

	assert_eq!(
		musicbrainz(&mut Refusing, &script, "http://127.0.0.1:9", MBID, URL)
			.unwrap_err()
			.to_string(),
		"refused"
	);
}
