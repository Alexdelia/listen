mod absorb;
#[cfg(test)]
mod absorb_test;
mod board;
#[cfg(test)]
mod board_test;
mod build;
#[cfg(test)]
mod build_test;
pub mod decide;
mod dump;
#[cfg(test)]
mod dump_test;
mod index;
mod keep;
#[cfg(test)]
mod keep_test;
#[cfg(test)]
mod lib_test;
mod listener;
pub mod own;
#[cfg(test)]
mod own_test;
mod parallel;
#[cfg(test)]
mod parallel_test;
mod part;
mod partial;
#[cfg(test)]
mod partial_test;
mod play;
mod progress;
mod query;
#[cfg(test)]
mod query_test;
mod recording_listener;
#[cfg(test)]
mod recording_listener_test;
mod shard;
#[cfg(test)]
mod shard_test;
#[cfg(test)]
mod test_support;
pub mod user_stat;
mod work;
#[cfg(test)]
mod work_test;

use std::{cmp::Ordering, path::Path};

use uuid::Uuid;

use console::style;
use dump::Listen;

pub use decide::Decide;
pub use index::{Gap, Index, Meta};

const STANDING: &str = "the index as it stands";

pub struct Seed {
	pub mbid: Uuid,
	pub q: u8,
}

#[must_use]
pub fn ready() -> bool {
	index::dir().is_ok_and(|dir| index::built(&dir))
}

pub fn standing() -> miette::Result<Option<Index>> {
	let dir = index::dir()?;

	if !index::readable(&dir) {
		return Ok(None);
	}

	index::open(&dir).map(Some)
}

pub fn ensure(declared: &[Seed], decide: &dyn Decide) -> miette::Result<Index> {
	let dir = index::dir()?;

	if let Some(listen) = to_build_from(&dir, decide)? {
		rebuilt(&dir, &listen, declared)?;
	} else {
		user_stat::derive(&dir)?;

		if let Some(listen) = repaired(&dir, decide)? {
			rebuilt(&dir, &listen, declared)?;
		}
	}

	absorbed(&dir, decide)?;
	recording_listener::derive(&dir)?;

	dump::artist_link(&dir.join(index::layout::ARTIST_LINK), decide)?;

	index::open(&dir)
}

fn to_build_from(dir: &Path, decide: &dyn Decide) -> miette::Result<Option<Listen>> {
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

fn worth_rebuilding(dir: &Path, listen: &Listen, built: &str) -> Option<String> {
	if newer(listen, built) {
		return Some(format!(
			"newer than the index built from {}",
			style(built).bold()
		));
	}

	index::predates_stat(dir)
		.then(|| "the index it was built for predates its listener stat".to_owned())
}

fn newer(listen: &Listen, built: &str) -> bool {
	dump::compare(&listen.name, built).is_none_or(Ordering::is_gt)
}

fn asked(listen: &Listen, reason: &str, decide: &dyn Decide) -> miette::Result<bool> {
	progress::say(format!(
		"\n{}{}{}",
		style("listen dump ").dim(),
		style(&listen.name).dim().bold(),
		style(format!(
			" unpacked, {reason}, \
		rebuilding replaces the index, resets what it absorbed and may be long"
		))
		.dim()
	));

	progress::confirm(decide, "rebuild index", true)
}

fn rebuilt(dir: &Path, listen: &Listen, declared: &[Seed]) -> miette::Result<()> {
	build::run(dir, listen, declared)?;

	dump::discard(listen)
}

fn repaired(dir: &Path, decide: &dyn Decide) -> miette::Result<Option<Listen>> {
	let meta = index::meta::read(dir)?;

	if meta.gap.is_empty() {
		return Ok(None);
	}

	let Some(dump) = dump::listed(dump::repairable(&meta.dump), STANDING).flatten() else {
		return Ok(None);
	};

	dump::repair(&dump, decide)
}

fn absorbed(dir: &Path, decide: &dyn Decide) -> miette::Result<()> {
	let meta = index::meta::read(dir)?;

	let Some(pending) = dump::listed(dump::pending(meta.covered(), meta.through), STANDING) else {
		return Ok(());
	};

	if pending.is_empty() {
		return Ok(());
	}

	absorb::run(dir, &meta, &pending, decide)
}
