use console::style;

use super::{
	cache, dump,
	fetch::{self, ListenCount},
	gap::{self, Covered},
};

pub(super) struct Listened {
	pub count: ListenCount,
	pub covered: Covered,
}

pub(super) fn listened(username: &str, refresh: bool, api: bool) -> miette::Result<Listened> {
	if !api && let Some(held) = dump::listen(username, refresh)? {
		return Ok(Listened {
			covered: gap::covered(held.ago()?, &held.gap)?,
			count: held.counted(),
		});
	}

	Ok(Listened {
		count: listen(username, refresh)?,
		covered: gap::covered(0, &[])?,
	})
}

fn listen(username: &str, refresh: bool) -> miette::Result<ListenCount> {
	if !refresh && let Some(cached) = cache::listen::read(username)? {
		println!(
			"{} listen stat for {} ({} to update)\n",
			style("cached").bold().cyan(),
			style(&username).bold(),
			style("--refresh").bold()
		);
		return Ok(cached);
	}

	let listen = fetch::listen_count(username)?;
	cache::listen::write(username, &listen)?;
	println!(
		"{} {count} recording for {}\n",
		style("fetched").bold().green(),
		style(&username).bold(),
		count = listen.len()
	);

	Ok(listen)
}
