use console::Term;
use listen_terminal::Screen;
use miette::miette;

use crate::{cache, declaration::Source};

pub(super) enum Target {
	Username(String),
	Artist(Source),
}

pub(super) fn resolve(target: Option<&str>) -> miette::Result<Target> {
	match target.map(parse) {
		Some(Target::Artist(mbid)) => Ok(Target::Artist(mbid)),
		Some(Target::Username(username)) => Ok(Target::Username(cache::username::resolve(
			&cache::root()?,
			&Term::stderr(),
			&mut Screen,
			Some(&username),
		)?)),
		None => Ok(Target::Username(cache::username::resolve(
			&cache::root()?,
			&Term::stderr(),
			&mut Screen,
			None,
		)?)),
	}
}

pub(super) fn known(target: Option<&str>) -> miette::Result<Target> {
	if let Some(target) = target {
		return Ok(parse(target));
	}

	cache::username::read(&cache::root()?)?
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
		.map_or_else(|_| Target::Username(target.to_string()), Target::Artist)
}
