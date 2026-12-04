use std::{io::Write, path::Path};

use console::{Term, style};
use listen_process::Run;
use miette::IntoDiagnostic as _;

use crate::endpoint::Remote;

use super::{
	Client, SCOPE, held, login,
	stored::{Kept, store, stored},
	token,
};

pub(crate) fn acquire(
	remote: &Remote<'_>,
	client: &Client,
	root: &Path,
	out: &mut dyn Write,
	err: &mut dyn Write,
	term: &Term,
	runner: &dyn Run,
) -> miette::Result<Option<String>> {
	if let Some(access) = held::access(remote.clock) {
		return Ok(Some(access));
	}

	let Some(token) = obtained(remote, client, root, out, err, term, runner)? else {
		return Ok(None);
	};

	if let Some(refresh) = token.refresh.as_deref() {
		store(root, refresh)?;
	}
	held::keep(remote.clock, &token);

	Ok(Some(token.access))
}

fn obtained(
	remote: &Remote<'_>,
	client: &Client,
	root: &Path,
	out: &mut dyn Write,
	err: &mut dyn Write,
	term: &Term,
	runner: &dyn Run,
) -> miette::Result<Option<token::Token>> {
	match stored(root)? {
		Kept::Refresh(stored) => match token::refresh(remote, client, &stored)? {
			token::Refresh::Token(token) => return Ok(Some(token)),
			token::Refresh::Rejected => writeln!(
				err,
				"{}",
				style("musicbrainz login expired, logging in again").yellow()
			)
			.into_diagnostic()?,
		},
		Kept::Outscoped => writeln!(
			err,
			"{}",
			style(format!(
				"musicbrainz login predates the \"{SCOPE}\" scope, logging in again"
			))
			.yellow()
		)
		.into_diagnostic()?,
		Kept::Nothing => {}
	}

	login::run(remote, client, out, term, runner)
}
