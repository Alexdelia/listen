mod artist;
mod library;
mod pool;
#[cfg(test)]
mod pool_test;
mod recording;
mod recording_listener;
mod scan;
mod seed;
mod stage;
#[cfg(test)]
mod stage_test;
mod user_listen;
mod user_stat;
mod work;
#[cfg(test)]
mod work_test;

use std::path::Path;

use chrono::Utc;

use console::style;
use listen_cache as cache;

use crate::Seed;

use super::{dump::Listen, index, listener, parallel, progress};

use scan::Scan;

pub(super) fn run(dir: &Path, dump: &Listen, declared: &[Seed]) -> miette::Result<()> {
	let listener = pool::Listener {
		named: named()?,
		known: index::meta::own(dir),
	};
	let work = work::open(dir, &dump.name)?;

	announce(declared.len());

	let scan = Scan::of(&work, &dump.dir)?;

	seed::declare(&scan, declared)?;
	let library = library::of(&scan)?;

	let (recording, pool) = parallel::both(
		|| recording::of(&scan, &work, &library),
		|| pool::of(&scan, &library, declared.len(), listener),
	)?;

	work::exclude(&work, pool.own)?;

	let ((), (), row) = parallel::all(
		|| artist::of(&scan, &work, &recording),
		|| user_stat::of(&scan, &work, &library, &pool),
		|| user_listen::of(&scan, &work, &library, &pool, &recording),
	)?;

	recording_listener::of(&scan, &work)?;

	let meta = index::Meta {
		built: Utc::now().date_naive().to_string(),
		dump: dump.name.clone(),
		own: Some(pool.own),
		reached: None,
		through: None,
		gap: Vec::new(),
		absorbed: 0,
		user: scan.count(&pool.path)?,
		recording: scan.count(&recording)?,
		user_listen: row,
	};

	drop(scan);
	work::publish(&work, dir, &meta)?;
	work::release(&work);

	progress::say(style("index built").green().to_string());

	Ok(())
}

fn named() -> miette::Result<Option<u32>> {
	let Some(username) = cache::username::read()? else {
		return Ok(None);
	};

	listener::of(&username)
}

fn announce(declared: usize) {
	progress::say(format!(
		"\n{}{}{}\n",
		style("building index from ").dim(),
		style(declared).dim().bold(),
		style(
			" declared recording, \
		may be long, once per dump"
		)
		.dim()
	));
}
