use std::io::Write;

use console::Term;
use listen_process::Run;
use miette::IntoDiagnostic as _;

use crate::{
	endpoint::{Endpoint, Remote},
	format, open, prompt,
};

use super::{Client, SCOPE, token};

pub(super) fn authorize_url(endpoint: &Endpoint, client: &Client) -> String {
	format!(
		"{web}/oauth2/authorize?response_type=code&client_id={id}&redirect_uri={redirect}&scope={scope}",
		web = endpoint.musicbrainz_web,
		id = client.id,
		redirect = token::REDIRECT_URI.replace(':', "%3A"),
		scope = SCOPE.replace(' ', "+"),
	)
}

pub(super) fn run(
	remote: &Remote<'_>,
	client: &Client,
	out: &mut dyn Write,
	term: &Term,
	runner: &dyn Run,
) -> miette::Result<Option<token::Token>> {
	let login = prompt::confirm(term, "login to musicbrainz", true)?;

	if !login {
		return Ok(None);
	}

	let url = authorize_url(remote.endpoint, client);
	writeln!(out, "{}", format::url(&url)).into_diagnostic()?;
	open::open(runner, &url)?;

	let code = prompt::line(term, "authorization code")?;

	token::exchange(remote, client, &code).map(Some)
}
