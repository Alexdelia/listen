use std::{
	io::Write,
	path::{Path, PathBuf},
};

use console::style;
use listen_clock::Clock;

use crate::{Seed, dump::Listen, index, parallel, progress};

use super::{
	artist, library, meta, own::Listener, pool, recording, recording_listener, scan::Scan, seed,
	user_listen, user_stat, work,
};

pub(crate) fn run(
	dir: &Path,
	dump: &Listen,
	declared: &[Seed],
	named: Option<u32>,
	clock: &dyn Clock,
	keep: bool,
	err: &mut (dyn Write + Send),
) -> miette::Result<()> {
	let listener = Listener {
		known: index::meta::own(dir),
		named,
	};
	let work = work::open(dir, &dump.name)?;

	announce(err, declared.len())?;

	let scan = Scan::of(&work, &dump.dir, clock, keep, &mut *err)?;

	let library = prepared(&scan, declared)?;

	let (recording, pool) = parallel::both(
		|| recording::of(&scan, &work, &library),
		|| {
			pool::of(
				&scan,
				&library,
				declared.len(),
				listener,
				&mut scan.shared(),
			)
		},
	)?;

	work::exclude(&work, pool.own)?;

	let ((), (), row) = parallel::all(
		|| artist::of(&scan, &work, &recording),
		|| user_stat::of(&scan, &work, &library, &pool),
		|| user_listen::of(&scan, &work, &library, &pool, &recording),
	)?;

	recording_listener::of(&scan, &work)?;

	let counted = meta::of(&scan, clock, dump, &pool, &recording, row);

	drop(scan);
	counted.and_then(|built| work::publish(&work, dir, &built))?;
	work::release(err, &work, keep)?;

	progress::say(err, style("index built").green().to_string())
}

fn prepared(scan: &Scan<'_>, declared: &[Seed]) -> miette::Result<PathBuf> {
	seed::declare(scan, declared).map_or_else(Err, |()| library::of(scan))
}

fn announce(err: &mut dyn Write, declared: usize) -> miette::Result<()> {
	progress::say(
		err,
		format!(
			"\n{}{}{}\n",
			style("building index from ").dim(),
			style(declared).dim().bold(),
			style(
				" declared recording, \
		may be long, once per dump"
			)
			.dim()
		),
	)
}
