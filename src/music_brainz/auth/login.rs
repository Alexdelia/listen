use console::Term;

use crate::{format, open, prompt};

use super::{Client, SCOPE, token};

pub(super) fn run(client: &Client) -> miette::Result<Option<token::Token>> {
	let login = prompt::confirm(&Term::stderr(), "login to musicbrainz", true)?;

	if !login {
		return Ok(None);
	}

	let url = authorize_url(client);
	println!("{}", format::url(&url));
	open::open(&listen_process::System, &url)?;

	let code = prompt::line(&Term::stderr(), "authorization code")?;

	token::exchange(client, &code).map(Some)
}

pub(super) fn authorize_url(client: &Client) -> String {
	format!(
		"https://musicbrainz.org/oauth2/authorize?response_type=code&client_id={id}&redirect_uri={redirect}&scope={scope}",
		id = client.id,
		redirect = token::REDIRECT_URI.replace(':', "%3A"),
		scope = SCOPE.replace(' ', "+"),
	)
}
