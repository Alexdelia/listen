use std::path::{Path, PathBuf};

use async_std::task::block_on;
use console::Term;

use crate::{
	declaration::{Source, parse},
	env, library,
	prefetch::Prefetch,
	prompt,
};

use super::{
	channel::Status,
	filter, gain,
	process::process,
	progress::{self, Count},
	rate,
	rating::acquire_rating,
	refresh, report,
};

pub(crate) fn run(path: &Path, refresh_metadata: bool) -> miette::Result<()> {
	if refresh_metadata {
		gain::ready()?;
		let list = parse::parse(path)?;
		block_on(refresh::metadata::run(&list))?;
		return refresh::gain::run(&list);
	}

	env::load()?;

	let list = parse::parse(path)?;

	if let Err(e) = Prefetch::cached().and_then(|prefetch| prefetch.prune()) {
		eprintln!("{e:?}");
	}

	let pending = rate::pending(&list)?;

	let filter::Filtered { entry: sync, kept } = filter::sync(list)?;

	let remove = report::report(&sync);

	if remove {
		let yes = prompt::confirm(&Term::stderr(), "proceed with update", true)?;

		if !yes {
			return Ok(());
		}
	}

	let ungained = match gain::ready() {
		Ok(()) => Some(ungained(kept)),
		Err(e) => {
			eprintln!("{:?}", e.wrap_err("no replaygain is written this run"));
			None
		}
	};

	let (tx, rx) = async_std::channel::unbounded::<Status>();

	let rating = acquire_rating(pending, &tx);

	let total = Count {
		fetch: sync.fs.add.len(),
		gain: ungained
			.as_ref()
			.map_or(0, |ungained| sync.fs.add.len() + ungained.len()),
		remove: sync.fs.remove.len(),
		playlist: sync.q.len() + sync.playlist.len(),
		rating: rating.count(),
	};

	process(sync, ungained, rating.submit(), tx);
	println!();
	progress::render(total, &rx)
}

fn ungained(kept: Vec<Source>) -> Vec<PathBuf> {
	kept.into_iter()
		.map(library::recording::path)
		.filter(|path| !library::gain::carried(path))
		.collect()
}
