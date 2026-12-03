use std::{cmp::Ordering, io::Write, path::Path};

use console::style;
use listen_cache::{root, username};
use listen_clock::{Clock, Wall};
use listen_process::System;
use listen_terminal::Complaint;

use crate::{
	Decide, Seed, build,
	dump::{self, Listen},
	index, keep, listener, progress,
};

pub(super) fn named() -> miette::Result<Option<u32>> {
	let cache = root()?;

	let Some(name) = username::read(&cache)? else {
		return Ok(None);
	};

	listener::of(&System, &Wall, &mut Complaint, dump::OVER, &cache, &name)
}

pub(super) fn to_build_from(dir: &Path, decide: &dyn Decide) -> miette::Result<Option<Listen>> {
	if !index::scanned(dir) {
		return dump::listen(
			&System,
			&Wall,
			&mut Complaint,
			keep::requested(),
			&root()?,
			decide,
		)
		.map(Some);
	}

	let Some(listen) = dump::unpacked(&root()?)? else {
		return Ok(None);
	};

	let built = index::meta::read(dir)?.dump;

	let Some(reason) = worth_rebuilding(dir, &listen, &built) else {
		return Ok(None);
	};

	Ok(asked(&listen, &reason, decide, &mut Complaint)?.then_some(listen))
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
	clock: &dyn Clock,
	keep: bool,
	err: &mut (dyn Write + Send),
) -> miette::Result<()> {
	build::run(dir, listen, declared, named, clock, keep, err)?;

	dump::discard(err, listen, keep)
}
