use std::{
	ffi::OsString,
	fs,
	io::Write,
	path::{Path, PathBuf},
};

use console::{Term, strip_ansi_codes};
use listen_agent::test_support::Answer;
use listen_prompt::test_support::typing::typing;
use serde_json::{Value, json};
use smol::block_on;

use crate::{
	r#match::{
		desk::Desk,
		run::run_on,
		test_support::{Bench, SONG_LINE, failed, printed, ran},
		verify::watch,
	},
	test_support::Scratch,
	world::test_support::{RefusingOn, mute},
};

const MBID: &str = "6a04afe4-cf2f-4052-a1e5-b6eea14eaefd";
const SOUNDCLOUD: &str = "https://soundcloud.com/ateam/bad-apple";
const VIDEO_LINE: &str = "Bad Apple!! (PV)\tNA\tNA\tvideo\tNA\n";
const EMPTY_DECLARATION: &str = "[\n]\n";
const RECORDING_LINE: &str = "Bad Apple!! - ? 3:59\n";

struct Played {
	declaration: String,
	declared: miette::Result<bool>,
	out: String,
	program: Vec<OsString>,
	suggested: Vec<Option<String>>,
}

fn recording_with(relation: &[Value]) -> Answer {
	let body = json!({
		"id": MBID,
		"title": " Bad Apple!! ",
		"length": 239_400_u32,
		"relations": relation,
	});

	Answer::new(200, body.to_string().as_bytes())
}

fn linked(url: &str) -> Value {
	json!({
		"type": "free streaming",
		"type-id": "00000000-0000-0000-0000-000000000000",
		"direction": "forward",
		"target-type": "url",
		"ended": false,
		"url": {"id": "11111111-1111-1111-1111-111111111111", "resource": url},
	})
}

fn youtube_music(id: &str) -> Value {
	linked(&format!("https://music.youtube.com/watch?v={id}"))
}

fn page_naming(id: &str) -> Answer {
	Answer::new(
		200,
		format!("<link rel=\"canonical\" href=\"https://music.youtube.com/watch?v={id}\">")
			.as_bytes(),
	)
}

fn declaration_in(scratch: &Scratch) -> PathBuf {
	declaration_holding(scratch, EMPTY_DECLARATION)
}

fn declaration_holding(scratch: &Scratch, content: &str) -> PathBuf {
	let declaration = scratch.path().join("listen.ron");
	fs::write(&declaration, content).expect("the declaration is written");
	declaration
}

fn matched(
	bench: &Bench,
	declaration: &Path,
	out: &mut (dyn Write + Send),
	term: &Term,
	recommend: bool,
) -> (miette::Result<bool>, Vec<Option<String>>) {
	let mut desk = Desk {
		declaration,
		out,
		recommend,
		term,
	};

	let declared = block_on(run_on(&mut desk, &bench.reach(), MBID, &mut Vec::new()));

	(declared, bench.suggested.taken())
}

fn play(name: &str, bench: &Bench, keystroke: &str, recommend: bool) -> Played {
	play_on(name, bench, keystroke, recommend, EMPTY_DECLARATION)
}

fn play_on(name: &str, bench: &Bench, keystroke: &str, recommend: bool, content: &str) -> Played {
	let scratch = Scratch::new(name);
	let declaration = declaration_holding(&scratch, content);
	let (_keyboard, term) = typing(keystroke).expect("the keystroke is typed");
	let mut out = Vec::new();

	let (declared, suggested) = matched(bench, &declaration, &mut out, &term, recommend);

	Played {
		declared,
		declaration: fs::read_to_string(&declaration).unwrap(),
		out: strip_ansi_codes(&String::from_utf8(out).unwrap()).into_owned(),
		program: bench
			.script
			.calls()
			.iter()
			.map(|call| call.program().to_owned())
			.collect(),
		suggested,
	}
}

fn failure(
	bench: &Bench,
	declaration: &Path,
	out: &mut (dyn Write + Send),
	term: &Term,
	recommend: bool,
) -> String {
	let (declared, _started) = matched(bench, declaration, out, term, recommend);

	assert!(!bench.suggested.ended().contains(&"attached"));
	declared.unwrap_err().to_string()
}

fn refused_on(word: &'static str, bench: &Bench, keystroke: &str) -> String {
	let scratch = Scratch::new("refused");
	let (_keyboard, term) = typing(keystroke).expect("the keystroke is typed");

	failure(
		bench,
		&declaration_in(&scratch),
		&mut RefusingOn(word),
		&term,
		false,
	)
}

fn stopped(bench: &Bench, keystroke: &str, recommend: bool) -> String {
	let scratch = Scratch::new("stopped");
	let (_keyboard, term) = typing(keystroke).expect("the keystroke is typed");

	failure(
		bench,
		&declaration_in(&scratch),
		&mut Vec::new(),
		&term,
		recommend,
	)
}

fn undeclarable(bench: &Bench, keystroke: &str) {
	let scratch = Scratch::new("undeclarable");
	let (_keyboard, term) = typing(keystroke).expect("the keystroke is typed");
	let absent = scratch.path().join("listen.ron");

	let error = failure(bench, &absent, &mut Vec::new(), &term, false);

	assert_eq!(error, format!("cannot read {}", absent.display()));
}

fn entry_with(quality: &str) -> String {
	format!("[\n\t(s: \"{MBID}\", q: {quality}, playlist: []),\n]\n")
}

fn program(list: &[&str]) -> Vec<OsString> {
	list.iter().map(OsString::from).collect()
}

#[test]
fn a_recording_without_a_title_is_an_error() {
	let body = json!({"id": MBID, "title": "  ", "length": 239_000_u32});
	let bench = Bench::new(
		vec![Answer::new(200, body.to_string().as_bytes())],
		Vec::new(),
	);

	let played = play("untitled", &bench, "", false);

	assert_eq!(
		played.declared.unwrap_err().to_string(),
		format!("recording {MBID} has no title")
	);
	assert_eq!(played.out, "");
}

#[test]
fn a_recording_without_a_length_is_an_error() {
	let body = json!({"id": MBID, "title": "Bad Apple!!"});
	let bench = Bench::new(
		vec![Answer::new(200, body.to_string().as_bytes())],
		Vec::new(),
	);

	let played = play("lengthless", &bench, "", false);

	assert_eq!(
		played.declared.unwrap_err().to_string(),
		"recording Bad Apple!! has no length, cannot confirm match by duration"
	);
}

#[test]
fn a_recording_musicbrainz_refuses_is_an_error() {
	let bench = Bench::new(vec![Answer::new(404, b"{}")], Vec::new());

	let played = play("unfetched", &bench, "", false);

	assert!(
		played
			.declared
			.unwrap_err()
			.to_string()
			.starts_with(&format!("failed to fetch recording {MBID}\n"))
	);
	assert_eq!(played.out, "");
}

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
fn a_replacement_recommended_and_declined_drops_the_suggestion_it_started() {
	let bench = Bench::new(
		vec![
			recording_with(&[youtube_music("dead")]),
			page_naming("alive"),
		],
		vec![failed("gone"), printed(SONG_LINE), ran(), ran()],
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
		vec![failed("gone"), printed(SONG_LINE), ran(), ran()],
	);

	let played = play("replacement", &bench, "", false);

	assert!(played.declared.unwrap());
	assert_eq!(
		played.out,
		format!(
			"{RECORDING_LINE}Bad Apple!! - Ateam 3:59\n{url}\nmusicbrainz add free streaming relationship (copied)\n",
			url = watch("alive")
		)
	);
	assert_eq!(
		played.program,
		program(&["yt-dlp", "yt-dlp", "wl-copy", "xdg-open"])
	);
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
			ran(),
		],
	);

	let played = play("video", &bench, "", false);

	assert!(played.declared.unwrap());
	assert_eq!(
		played.program,
		program(&["yt-dlp", "yt-dlp", "yt-dlp", "wl-copy", "xdg-open"])
	);
	assert_eq!(played.declaration, entry_with("?"));
	assert_eq!(played.suggested, [Some(watch("song"))]);
}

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
			ran(),
		],
	);

	let played = play("dead", &bench, "y\n", false);

	assert!(played.declared.unwrap());
	assert_eq!(
		played.out,
		format!(
			"{RECORDING_LINE}Bad Apple!! - Ateam 3:59\n{url}\nmusicbrainz add free streaming relationship (copied)\n",
			url = watch("song")
		)
	);
	assert_eq!(
		played.program,
		program(&[
			"yt-dlp", "yt-dlp", "yt-dlp", "xdg-open", "wl-copy", "xdg-open"
		])
	);
	assert_eq!(played.suggested, [Some(watch("song"))]);
}

#[test]
fn no_link_is_searched_opened_confirmed_then_recorded() {
	let bench = Bench::new(
		vec![recording_with(&[])],
		vec![printed("song\n"), printed(SONG_LINE), ran(), ran(), ran()],
	);

	let played = play("no_link", &bench, "y\n", false);

	assert!(played.declared.unwrap());
	assert_eq!(
		played.program,
		program(&["yt-dlp", "yt-dlp", "xdg-open", "wl-copy", "xdg-open"])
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
fn a_declared_recording_is_suggested_once_its_q_is_said() {
	let bench = Bench::new(vec![recording_with(&[linked(SOUNDCLOUD)])], Vec::new());

	let played = play_on("declared_kept", &bench, "", false, &entry_with("2"));

	assert!(played.declared.unwrap());
	assert_eq!(played.suggested, [Some(SOUNDCLOUD.to_owned())]);
	assert_eq!(bench.suggested.ended(), ["attached"]);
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
fn a_recording_line_refused_is_an_error() {
	let bench = Bench::new(vec![recording_with(&[linked(SOUNDCLOUD)])], Vec::new());

	assert_eq!(refused_on("Bad Apple", &bench, ""), "refused");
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
fn a_replacement_that_cannot_be_copied_is_an_error() {
	let bench = Bench::new(
		vec![
			recording_with(&[youtube_music("dead")]),
			page_naming("alive"),
		],
		vec![failed("gone"), printed(SONG_LINE)],
	);

	assert_eq!(stopped(&bench, "", false), "failed to execute wl-copy");
}

#[test]
fn an_upgrade_that_cannot_be_copied_is_an_error() {
	let bench = Bench::new(
		vec![recording_with(&[youtube_music("clip")])],
		vec![printed(VIDEO_LINE), printed("song\n"), printed(SONG_LINE)],
	);

	assert_eq!(stopped(&bench, "", false), "failed to execute wl-copy");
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
fn a_searched_song_that_cannot_be_copied_is_an_error() {
	let bench = Bench::new(
		vec![recording_with(&[])],
		vec![printed("song\n"), printed(SONG_LINE), ran()],
	);

	assert_eq!(stopped(&bench, "y\n", false), "failed to execute wl-copy");
}

#[test]
fn a_searched_song_that_cannot_be_declared_is_an_error() {
	let bench = Bench::new(
		vec![recording_with(&[])],
		vec![printed("song\n"), printed(SONG_LINE), ran(), ran(), ran()],
	);

	undeclarable(&bench, "y\n");
}

#[test]
fn what_the_suggestion_says_lands_on_out_after_the_declare() {
	let mut bench = Bench::new(vec![recording_with(&[linked(SOUNDCLOUD)])], Vec::new());
	bench.suggested.said = Some("suggested");

	let played = play("suggestion_said", &bench, "", false);

	assert!(played.declared.unwrap());
	assert_eq!(
		played.out,
		format!("{RECORDING_LINE}soundcloud link already on musicbrainz\nsuggested\n")
	);
}

#[test]
fn a_suggestion_that_cannot_be_written_fails_the_match() {
	let mut bench = Bench::new(vec![recording_with(&[linked(SOUNDCLOUD)])], Vec::new());
	bench.suggested.said = Some("suggested");
	let scratch = Scratch::new("suggestion_refused");
	let (_keyboard, term) = typing("").expect("the keystroke is typed");

	let (declared, suggested) = matched(
		&bench,
		&declaration_in(&scratch),
		&mut RefusingOn("suggested"),
		&term,
		false,
	);

	assert_eq!(declared.unwrap_err().to_string(), "refused");
	assert_eq!(suggested, [Some(SOUNDCLOUD.to_owned())]);
}
