use std::{cmp::Ordering, io::Write, path::Path};

use console::style;
use listen_cache::username;

use crate::{
	Decide, Seed, Source, build,
	dump::{self, Listen},
	index, listener, progress,
};

pub(super) fn named(source: &Source<'_>, err: &mut dyn Write) -> miette::Result<Option<u32>> {
	let Some(name) = username::read(source.cache)? else {
		return Ok(None);
	};

	listener::of(
		source.run,
		source.clock,
		source.agent,
		err,
		source.over,
		source.cache,
		&name,
	)
}

pub(super) fn to_build_from(
	dir: &Path,
	source: &Source<'_>,
	err: &mut dyn Write,
	decide: &dyn Decide,
) -> miette::Result<Option<Listen>> {
	if !index::scanned(dir) {
		return dump::listen(
			source.run,
			source.clock,
			err,
			source.keep,
			source.cache,
			decide,
		)
		.map(Some);
	}

	let Some(listen) = dump::unpacked(source.cache)? else {
		return Ok(None);
	};
	let built = index::meta::read(dir)?.dump;

	let Some(reason) = worth_rebuilding(dir, &listen, &built) else {
		return Ok(None);
	};

	Ok(asked(&listen, &reason, decide, err)?.then_some(listen))
}

pub(super) fn worth_rebuilding(dir: &Path, listen: &Listen, built: &str) -> Option<String> {
	if newer(listen, built) {
		return Some(format!(
			"newer than the index built from {}",
			style(built).bold()
		));
	}

	index::predates_stat(dir)
		.then(|| "the index it was built for predates its listener stat".to_owned())
}

pub(super) fn newer(listen: &Listen, built: &str) -> bool {
	dump::compare(&listen.name, built).is_none_or(Ordering::is_gt)
}

pub(super) fn asked(
	listen: &Listen,
	reason: &str,
	decide: &dyn Decide,
	err: &mut dyn Write,
) -> miette::Result<bool> {
	progress::say(
		err,
		format!(
			"\n{}{}{}",
			style("listen dump ").dim(),
			style(&listen.name).dim().bold(),
			style(format!(
				" unpacked, {reason}, \
		rebuilding replaces the index, resets what it absorbed and may be long"
			))
			.dim()
		),
	)?;

	progress::confirm(decide, "rebuild index", true)
}

pub(super) fn rebuilt(
	dir: &Path,
	listen: &Listen,
	declared: &[Seed],
	named: Option<u32>,
	source: &Source<'_>,
	err: &mut (dyn Write + Send),
) -> miette::Result<()> {
	build::run(dir, listen, declared, named, source.clock, source.keep, err)?;

	dump::discard(err, listen, source.keep)
}
