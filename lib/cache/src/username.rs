use std::{
	io::Write,
	path::{Path, PathBuf},
};

use console::{Term, style};
use listen_prompt::{confirm, line};
use miette::IntoDiagnostic as _;

use crate::text;

const FILE: &str = "username";

pub fn resolve(
	dir: &Path,
	term: &Term,
	out: &mut dyn Write,
	username: Option<&str>,
) -> miette::Result<String> {
	if let Some(given) = username {
		remember(dir, term, out, given)?;
		return Ok(given.to_owned());
	}

	if let Some(cached) = read(dir)? {
		return Ok(cached);
	}

	let typed = line(term, "listenbrainz username")?;
	store(dir, &typed)?;

	Ok(typed)
}

fn path(dir: &Path) -> PathBuf {
	dir.join(FILE)
}

pub fn read(dir: &Path) -> miette::Result<Option<String>> {
	text::read(&path(dir))
}

fn remember(dir: &Path, term: &Term, out: &mut dyn Write, username: &str) -> miette::Result<()> {
	let Some(remembered) = read(dir)? else {
		return store(dir, username);
	};

	if remembered == username || !instead(term, out, &remembered, username)? {
		return Ok(());
	}

	store(dir, username)
}

fn instead(
	term: &Term,
	out: &mut dyn Write,
	remembered: &str,
	username: &str,
) -> miette::Result<bool> {
	writeln!(
		out,
		"\n{}{}",
		style(remembered).bold(),
		style(
			" is the name remembered, \
		which is the listener an index build calls its own \
		and leaves out of what it recommends"
		)
		.dim()
	)
	.into_diagnostic()?;

	confirm(
		term,
		&format!("remember {} instead", style(username).bold()),
		false,
	)
}

fn store(dir: &Path, username: &str) -> miette::Result<()> {
	text::write(&path(dir), username)
}
