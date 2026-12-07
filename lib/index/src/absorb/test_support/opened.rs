use std::path::PathBuf;

use super::{
	super::{
		super::index::{self, Meta},
		held::Held,
		reach::taken,
		work::{self, Reach},
	},
	baseline::built,
	incremental::incremental,
	listen::day,
	window::BUILT,
};

pub(in crate::absorb) struct Opened {
	pub db: duckdb::Connection,
	pub dir: PathBuf,
	pub index: PathBuf,
	pub meta: Meta,
	pub reach: Reach,
	pub work: PathBuf,
}

impl Opened {
	pub(in crate::absorb) fn held(&self) -> Held<'_> {
		Held {
			index: &self.index,
			meta: &self.meta,
			work: &self.work,
		}
	}
}

pub(in crate::absorb) fn opened(name: &str) -> Opened {
	let (dir, index, meta) = built(name);
	let work = work::open(&index, meta.covered()).unwrap();
	let db = index::session::of(&work).unwrap();
	let reach = work::reach(&work, &meta);

	Opened {
		db,
		dir,
		index,
		meta,
		reach,
		work,
	}
}

pub(in crate::absorb) fn folded(name: &str) -> Opened {
	let mut opened = opened(name);

	taken(
		&opened.db,
		&opened.work,
		&mut opened.reach,
		&incremental(&opened.dir, BUILT, &day()),
		false,
		&mut Vec::new(),
	)
	.unwrap();

	opened
}
