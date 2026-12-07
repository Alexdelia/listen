use std::time::Duration;

use miette::miette;
use serde::Deserialize;

use crate::{endpoint::Remote, meta_brainz::Sent, music_brainz};

use super::Client;

pub(super) const REDIRECT_URI: &str = "urn:ietf:wg:oauth:2.0:oob";

const FAILURE: &str = "failed to reach musicbrainz oauth";
const INVALID_GRANT: &str = "invalid_grant";

pub(super) struct Token {
	pub access: String,
	pub lasts: Option<Duration>,
	pub refresh: Option<String>,
}

pub(super) enum Refresh {
	Rejected,
	Token(Token),
}

struct Refusal {
	error: miette::Report,
	invalid_grant: bool,
}

enum Reply {
	Refused(Refusal),
	Token(Token),
}

#[derive(Deserialize)]
struct ErrorPayload {
	error: String,
}

#[derive(Deserialize)]
struct Payload {
	access_token: String,
	expires_in: Option<u64>,
	refresh_token: Option<String>,
}

pub(super) fn exchange(remote: &Remote<'_>, client: &Client, code: &str) -> miette::Result<Token> {
	match request(
		remote,
		&[
			("grant_type", "authorization_code"),
			("code", code),
			("client_id", &client.id),
			("client_secret", &client.secret),
			("redirect_uri", REDIRECT_URI),
		],
	)? {
		Reply::Token(token) => Ok(token),
		Reply::Refused(refusal) => Err(refusal.error),
	}
}

pub(super) fn refresh(
	remote: &Remote<'_>,
	client: &Client,
	refresh_token: &str,
) -> miette::Result<Refresh> {
	match request(
		remote,
		&[
			("grant_type", "refresh_token"),
			("refresh_token", refresh_token),
			("client_id", &client.id),
			("client_secret", &client.secret),
		],
	)? {
		Reply::Token(token) => Ok(Refresh::Token(token)),
		Reply::Refused(refusal) if refusal.invalid_grant => Ok(Refresh::Rejected),
		Reply::Refused(refusal) => Err(refusal.error),
	}
}

fn is_invalid_grant(body: &str) -> bool {
	serde_json::from_str::<ErrorPayload>(body).is_ok_and(|payload| payload.error == INVALID_GRANT)
}

fn request(remote: &Remote<'_>, form: &[(&str, &str)]) -> miette::Result<Reply> {
	let Sent { body, status } = music_brainz::post_once(
		remote,
		&format!("{web}/oauth2/token", web = remote.endpoint.musicbrainz_web),
		&|request| request.send_form(form.iter().copied()),
		FAILURE,
	)?;

	if !status.is_success() {
		return Ok(Reply::Refused(Refusal {
			error: miette!("musicbrainz oauth refused the request ({status})\n{body}"),
			invalid_grant: is_invalid_grant(&body),
		}));
	}

	let payload = serde_json::from_str::<Payload>(&body)
		.map_err(|error| miette!("failed to parse musicbrainz oauth response\n{error}"))?;

	Ok(Reply::Token(Token {
		access: payload.access_token,
		lasts: payload.expires_in.map(Duration::from_secs),
		refresh: payload.refresh_token,
	}))
}
