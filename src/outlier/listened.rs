use std::{io::Write, path::Path};

use console::style;
use miette::IntoDiagnostic as _;

use crate::endpoint::Remote;

use super::{
	cache,
	dump::{self, Access, Held},
	fetch::{self, ListenCount},
	gap::{self, Covered},
};

pub(super) struct Listened {
	pub count: ListenCount,
	pub covered: Covered,
}

pub(super) fn dumped(
	access: &Access<'_>,
	out: &mut dyn Write,
	err: &mut (dyn Write + Send),
	username: &str,
	refresh: bool,
	api: bool,
) -> miette::Result<Option<Held>> {
	if api {
		return Ok(None);
	}

	dump::listen(access, out, err, username, refresh)
}

pub(super) fn listened(
	remote: &Remote<'_>,
	cache: &Path,
	out: &mut dyn Write,
	err: &mut dyn Write,
	username: &str,
	refresh: bool,
	held: Option<&Held>,
) -> miette::Result<Listened> {
	if let Some(known) = held {
		return known
			.ago(remote.clock)
			.and_then(|ago| gap::covered(remote.clock, out, err, ago, &known.gap))
			.map(|covered| Listened {
				count: known.counted(),
				covered,
			});
	}

	Ok(Listened {
		count: listen(remote, cache, out, err, username, refresh)?,
		covered: Covered {
			ago: 0,
			gap: Vec::new(),
		},
	})
}

fn listen(
	remote: &Remote<'_>,
	cache: &Path,
	out: &mut dyn Write,
	err: &mut dyn Write,
	username: &str,
	refresh: bool,
) -> miette::Result<ListenCount> {
	if !refresh && let Some(cached) = cache::listen::read(cache, username)? {
		writeln!(
			out,
			"{} listen stat for {} ({} to update)\n",
			style("cached").bold().cyan(),
			style(&username).bold(),
			style("--refresh").bold()
		)
		.into_diagnostic()?;

		return Ok(cached);
	}

	let fetched = fetch::listen_count(remote, err, username)?;
	cache::listen::write(cache, username, &fetched)?;
	writeln!(
		out,
		"{} {count} recording for {}\n",
		style("fetched").bold().green(),
		style(&username).bold(),
		count = fetched.len()
	)
	.into_diagnostic()?;

	Ok(fetched)
}
