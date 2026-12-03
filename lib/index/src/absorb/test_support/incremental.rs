use std::{
	fs,
	path::{Path, PathBuf},
};

use super::{
	super::super::dump::Incremental,
	shard::shard,
	window::{BUILT, LATER, NEXT},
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
