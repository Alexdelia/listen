use std::{
	fs,
	path::{Path, PathBuf},
};

use super::window::{BUILT, LATER, NEXT};
use crate::{
	dump::{Incremental, Pending},
	test_support::{
		chain::{staged, waiting},
		listen_dump::shard,
	},
};

const NAME: &str = "listenbrainz-dump-2594-20260713-000003-incremental";

pub(in crate::absorb) fn incremental(dir: &Path, start: &str, row: &[String]) -> Incremental {
	let into = dir.join("incremental");
	shard(&into, row);

	Incremental {
		dir: into,
		name: NAME.to_owned(),
		number: 2594,
		start: start.to_owned(),
		end: NEXT.to_owned(),
	}
}

pub(in crate::absorb) fn following(dir: &Path, row: &[String]) -> Incremental {
	let into = dir.join("following");
	shard(&into, row);

	Incremental {
		dir: into,
		name: "listenbrainz-dump-2595-20260714-000003-incremental".to_owned(),
		number: 2595,
		start: NEXT.to_owned(),
		end: LATER.to_owned(),
	}
}

pub(in crate::absorb) fn listenless(dir: &Path) -> Incremental {
	let into = dir.join("listenless");
	fs::create_dir_all(&into).unwrap();
	fs::write(into.join("COPYING"), b"").unwrap();

	over(into)
}

pub(in crate::absorb) fn torn(dir: &Path) -> Incremental {
	let into = dir.join("torn");
	fs::create_dir_all(&into).unwrap();
	fs::write(into.join("0.parquet"), b"not a parquet footer").unwrap();

	over(into)
}

fn over(into: PathBuf) -> Incremental {
	Incremental {
		dir: into,
		name: NAME.to_owned(),
		number: 2594,
		start: BUILT.to_owned(),
		end: NEXT.to_owned(),
	}
}

pub(crate) fn pending() -> Pending {
	waiting(2594, "20260713", "000003")
}

pub(crate) fn published(cache: &Path, pending: &Pending, row: &[String]) {
	let root = cache.join("dump");
	fs::create_dir_all(&root).unwrap();

	staged(&root, pending, [BUILT, NEXT], &|stage| shard(stage, row));
}
