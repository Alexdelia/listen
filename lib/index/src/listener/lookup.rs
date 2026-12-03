use console::style;
use listen_clock::Wall;
use listen_process::System;
use listen_terminal::Complaint;

use crate::{
	dump::{self, Search},
	progress,
};

use super::cache::{self, Named};

pub(crate) fn of(username: &str) -> miette::Result<Option<u32>> {
	if cfg!(test) {
		return Ok(None);
	}

	let read = cache::read(username)?;

	if let Some(Named { id: Some(id), .. }) = read {
		return Ok(Some(id));
	}

	let past = read.and_then(|named| named.reach);

	looking(username)?;

	let search = match dump::named(&System, &Wall, dump::OVER, username, past) {
		Ok(search) => search,
		Err(e) => {
			nameless(username, &format!("{e:?}"))?;
			return Ok(None);
		}
	};

	cache::write(
		username,
		&Named {
			id: search.id,
			reach: search.reach,
		},
	)?;
	told(username, &search, past)?;

	Ok(search.id)
}

fn looking(username: &str) -> miette::Result<()> {
	progress::say(
		&mut Complaint,
		format!(
			"{}{}{}",
			style("looking ").dim(),
			style(username).dim().bold(),
			style(
				" up in the listens dump, \
		which is what ties a name to the number its listens are dumped under, \
		once per name"
			)
			.dim()
		),
	)
}

fn told(username: &str, search: &Search, past: Option<u64>) -> miette::Result<()> {
	match search.id {
		Some(id) => progress::say(
			&mut Complaint,
			format!(
				"{} listens as {}",
				style(username).bold(),
				style(id).bold().green()
			),
		),
		None if search.reach == past => progress::say(
			&mut Complaint,
			format!(
				"{}{}{}",
				style(
					"no listens dump has been published since the one \
			"
				)
				.yellow(),
				style(username).bold().yellow(),
				style(
					" was already looked for in, \
			the listener the declaration singles out is used instead"
				)
				.yellow()
			),
		),
		None => progress::say(
			&mut Complaint,
			format!(
				"{}{}{}",
				style("nothing was listened to under ").yellow(),
				style(username).bold().yellow(),
				style(
					" over the dump that was read, \
			the listener the declaration singles out is used instead"
				)
				.yellow()
			),
		),
	}
}

fn nameless(username: &str, reason: &str) -> miette::Result<()> {
	progress::say(
		&mut Complaint,
		format!(
			"{}{}{}\n{reason}",
			style("cannot look ").yellow(),
			style(username).bold().yellow(),
			style(
				" up, \
		the listener the declaration singles out is used instead"
			)
			.yellow()
		),
	)
}
