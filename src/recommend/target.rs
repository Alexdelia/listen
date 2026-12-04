use std::{io::Write, path::Path};

use console::Term;
use miette::miette;

use crate::{cache, declaration::Source};

pub(super) enum Target {
	Artist(Source),
	Username(String),
}

pub(super) fn resolve(
	cache: &Path,
	term: &Term,
	out: &mut dyn Write,
	asked: Option<&str>,
) -> miette::Result<Target> {
	let username = match asked.map(parse) {
		Some(Target::Artist(mbid)) => return Ok(Target::Artist(mbid)),
		Some(Target::Username(username)) => Some(username),
		None => None,
	};

	cache::username::resolve(cache, term, out, username.as_deref()).map(Target::Username)
}

pub(super) fn known(cache: &Path, asked: Option<&str>) -> miette::Result<Target> {
	asked.map_or_else(|| remembered(cache), |given| Ok(parse(given)))
}

fn remembered(cache: &Path) -> miette::Result<Target> {
	cache::username::read(cache)?
		.map(Target::Username)
		.ok_or_else(|| {
			miette!(
				help = "name one: recommend --json <username>, or run once without --json",
				"no listenbrainz username remembered"
			)
		})
}

pub(super) fn parse(target: &str) -> Target {
	target
		.parse()
		.map_or_else(|_| Target::Username(target.to_owned()), Target::Artist)
}
