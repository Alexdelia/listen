use std::{io::Write, path::Path};

use listen_clock::Clock;
use listen_process::Run;
use ureq::Agent;

use crate::dump;

use super::{
	cache::{self, Named},
	notice::{looking, nameless, told},
};

pub(crate) fn of(
	run: &dyn Run,
	clock: &dyn Clock,
	agent: &Agent,
	err: &mut dyn Write,
	over: &str,
	cache: &Path,
	username: &str,
) -> miette::Result<Option<u32>> {
	let read = cache::read(cache, username)?;

	if let Some(id) = read.as_ref().and_then(|named| named.id) {
		return Ok(Some(id));
	}

	let past = read.and_then(|named| named.reach);

	looking(err, username)?;

	let search = match dump::named(run, clock, agent, over, username, past) {
		Ok(search) => search,
		Err(error) => {
			nameless(err, username, &format!("{error:?}"))?;
			return Ok(None);
		}
	};

	cache::write(
		cache,
		username,
		&Named {
			id: search.id,
			reach: search.reach,
		},
	)?;
	told(err, username, &search, past)?;

	Ok(search.id)
}
