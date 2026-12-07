use std::io::Write;

use console::style;
use miette::IntoDiagnostic as _;

use crate::env::{self, Var};

pub(crate) struct Client {
	pub id: String,
	pub secret: String,
}

impl Client {
	pub(super) fn from_env(err: &mut dyn Write) -> miette::Result<Option<Self>> {
		from_value(
			env::get_opt(Var::MusicBrainzClientId),
			env::get_opt(Var::MusicBrainzClientSecret),
			err,
		)
	}
}

pub(super) fn from_value(
	id_value: Option<String>,
	secret_value: Option<String>,
	err: &mut dyn Write,
) -> miette::Result<Option<Client>> {
	let Some(id) = credential(Var::MusicBrainzClientId, id_value, err)? else {
		return Ok(None);
	};
	let Some(secret) = credential(Var::MusicBrainzClientSecret, secret_value, err)? else {
		return Ok(None);
	};

	Ok(Some(Client { id, secret }))
}

fn credential(
	key: Var,
	found: Option<String>,
	err: &mut dyn Write,
) -> miette::Result<Option<String>> {
	let Some(value) = found else {
		return Ok(None);
	};

	if value.contains(char::is_whitespace) {
		writeln!(
			err,
			"{}{}{}",
			style("invalid ").yellow(),
			style(&key.key()).bold().yellow(),
			style(", nothing is submitted to musicbrainz").yellow()
		)
		.into_diagnostic()?;
		return Ok(None);
	}

	Ok(Some(value))
}

pub(crate) fn client(err: &mut dyn Write) -> miette::Result<Option<Client>> {
	Client::from_env(err)
}
