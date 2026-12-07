use std::{fs::File, io, os::unix::process::ExitStatusExt as _, process::ExitStatus};

use listen_agent::test_support::Answer;
use listen_process::{
	Call, Stream,
	test_support::{Reply, Script},
};
use listen_prompt::test_support::typing::typing;

use crate::{
	endpoint::{Endpoint, test_support::Local},
	format,
	music_brainz::auth::{
		Client,
		login::{authorize_url, run},
	},
	world::test_support::Refusing,
};

const GRANTED: &[u8] = br#"{"access_token":"A","refresh_token":"R","expires_in":3600}"#;

struct HangUp(Option<File>);

impl io::Write for HangUp {
	fn flush(&mut self) -> io::Result<()> {
		drop(self.0.take());

		Ok(())
	}

	fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
		self.flush().map(|()| buf.len())
	}
}

fn client() -> Client {
	Client {
		id: String::from("id"),
		secret: String::from("secret"),
	}
}

fn opened(status: i32) -> Script {
	Script::new(vec![Reply::Status(ExitStatus::from_raw(status))])
}

#[test]
fn the_login_asks_for_every_scope_the_run_submits_under() {
	assert!(authorize_url(&Endpoint::real(), &client()).ends_with("&scope=rating+tag"));
}

#[test]
fn the_login_url_is_built_on_the_musicbrainz_web_endpoint() {
	assert_eq!(
		authorize_url(&Endpoint::real(), &client()),
		"https://musicbrainz.org/oauth2/authorize?response_type=code&client_id=id&redirect_uri=urn%3Aietf%3Awg%3Aoauth%3A2.0%3Aoob&scope=rating+tag"
	);
}

#[test]
fn a_login_the_user_declines_ends_without_a_token() {
	let local = Local::in_turn(Vec::new());
	let (_keyboard, term) = typing("n").expect("the keystroke is typed");
	let script = Script::new(Vec::new());
	let mut out = Vec::<u8>::new();

	let token =
		run(&local.remote(), &client(), &mut out, &term, &script).expect("a declined login");

	assert!(token.is_none());
	assert_eq!(out, Vec::<u8>::new());
	assert_eq!(script.calls(), Vec::new());
}

#[test]
fn an_accepted_login_prints_the_url_opens_it_and_exchanges_the_code_typed() {
	let local = Local::in_turn(vec![Answer::new(200, GRANTED)]);
	let (_keyboard, term) = typing(concat!("y", "the-code\n")).expect("the keystroke is typed");
	let script = opened(0);
	let mut out = Vec::<u8>::new();

	let token = run(&local.remote(), &client(), &mut out, &term, &script)
		.expect("a login is made")
		.expect("a token is granted");

	let url = authorize_url(&local.endpoint, &client());
	assert_eq!(token.access, "A");
	assert_eq!(
		String::from_utf8(out).expect("the writer holds text"),
		format!("{}\n", format::url(&url))
	);
	assert_eq!(
		script.calls(),
		[Call::new("xdg-open")
			.argument(url)
			.stdout(Stream::Null)
			.stderr(Stream::Null)]
	);
	assert!(local.server.body_list()[0].contains("code=the-code"));
}

#[test]
fn a_browser_that_cannot_be_opened_ends_the_login_with_an_error() {
	let local = Local::in_turn(Vec::new());
	let (_keyboard, term) = typing("y").expect("the keystroke is typed");

	let error = run(
		&local.remote(),
		&client(),
		&mut Vec::new(),
		&term,
		&opened(256),
	)
	.map(drop)
	.expect_err("a failing browser is an error");

	assert!(error.to_string().starts_with("xdg-open could not open "));
	assert_eq!(local.server.path_list(), Vec::<String>::new());
}

#[test]
fn a_url_that_cannot_be_printed_ends_the_login_before_the_browser_opens() {
	let local = Local::in_turn(Vec::new());
	let (_keyboard, term) = typing("y").expect("the keystroke is typed");
	let script = opened(0);

	let error = run(&local.remote(), &client(), &mut Refusing, &term, &script)
		.map(drop)
		.expect_err("a refusing writer is an error");

	assert_eq!(error.to_string(), "refused");
	assert_eq!(script.calls(), Vec::new());
}

#[test]
fn a_terminal_that_cannot_be_read_ends_the_login_before_anything_is_printed() {
	let local = Local::in_turn(Vec::new());
	let (keyboard, term) = typing("y").expect("the keystroke is typed");
	drop(keyboard);
	let mut out = Vec::<u8>::new();

	let error = run(&local.remote(), &client(), &mut out, &term, &opened(0))
		.map(drop)
		.expect_err("a dropped pty is an error");

	assert!(format!("{error:?}").contains("cannot read stdin"));
	assert_eq!(out, Vec::<u8>::new());
}

#[test]
fn an_authorization_code_that_cannot_be_read_ends_the_login_with_an_error() {
	let local = Local::in_turn(Vec::new());
	let (keyboard, term) = typing("y").expect("the keystroke is typed");
	let script = opened(0);

	let error = run(
		&local.remote(),
		&client(),
		&mut HangUp(Some(keyboard)),
		&term,
		&script,
	)
	.map(drop)
	.expect_err("a pty hung up after the url is printed is an error");

	assert!(format!("{error:?}").contains("cannot read stdin"));
	assert_eq!(script.calls().len(), 1);
	assert_eq!(local.server.path_list(), Vec::<String>::new());
}
