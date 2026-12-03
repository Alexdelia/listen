use std::{cmp::Ordering, path::Path};

use console::style;
use listen_terminal::Complaint;

use crate::{
	Decide, Seed, build,
	dump::{self, Listen},
	index, keep, progress,
};

pub(super) fn to_build_from(dir: &Path, decide: &dyn Decide) -> miette::Result<Option<Listen>> {
	if !index::scanned(dir) {
		return dump::listen(decide).map(Some);
	}

	let Some(listen) = dump::unpacked()? else {
		return Ok(None);
	};

	let built = index::meta::read(dir)?.dump;

	let Some(reason) = worth_rebuilding(dir, &listen, &built) else {
		return Ok(None);
	};

	Ok(asked(&listen, &reason, decide)?.then_some(listen))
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

fn asked(listen: &Listen, reason: &str, decide: &dyn Decide) -> miette::Result<bool> {
	progress::say(
		&mut Complaint,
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

pub(super) fn rebuilt(dir: &Path, listen: &Listen, declared: &[Seed]) -> miette::Result<()> {
	build::run(dir, listen, declared)?;

	dump::discard(&mut Complaint, listen, keep::requested())
}
