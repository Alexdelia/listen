use std::{fs, path::PathBuf};

use crate::{
	dump::{
		incremental::test_support::archived,
		listen::{Listen, find::STAMP},
		rsync::HOST,
		test_support::Served,
	},
	test_support::scratch,
};

pub(in crate::dump) use crate::test_support::full_dump::{ARCHIVE, DUMP};

pub(in crate::dump) const CHECKSUM: &str = "listens.tar.sha256";
pub(in crate::dump) const STAMP_VALUE: &str = "20260712-000004";
const INSIDE: &str = "listenbrainz-listens-dump";

pub(in crate::dump) struct Planted {
	pub cache: PathBuf,
	pub from: PathBuf,
	pub root: PathBuf,
}

impl Planted {
	pub(in crate::dump) fn served(&self) -> Served {
		Served::of_dir(&self.from)
	}

	pub(in crate::dump) fn size(&self) -> u64 {
		fs::metadata(self.from.join(ARCHIVE)).map_or(0, |meta| meta.len())
	}
}

pub(in crate::dump) fn planted(tag: &str) -> Planted {
	let cache = scratch::of("listen", tag);
	let from = cache.join("from");
	let root = cache.join("dump");
	fs::create_dir_all(&from).unwrap();
	fs::create_dir_all(&root).unwrap();
	archived(
		&from,
		ARCHIVE,
		INSIDE,
		&[(STAMP, &format!("{STAMP_VALUE}\n")), ("0.parquet", "")],
	);

	Planted { cache, from, root }
}

pub(in crate::dump) fn checksummed(dump: &Planted) {
	fs::write(dump.root.join(CHECKSUM), format!("0123  {ARCHIVE}\n")).unwrap();
}

pub(in crate::dump) fn listen(dir: PathBuf) -> Listen {
	Listen {
		name: "test".to_owned(),
		dir,
	}
}

pub(in crate::dump) fn url() -> String {
	format!("{HOST}/listenbrainz/fullexport/{DUMP}/")
}
