use std::{fs, path::PathBuf};

use crate::{
	dump::{
		incremental::test_support::archived,
		listen::{Listen, find::STAMP},
		rsync::HOST,
	},
	test_support::scratch,
};

pub(in crate::dump) const ARCHIVE: &str = "listens.tar";
pub(in crate::dump) const CHECKSUM: &str = "listens.tar.sha256";
pub(in crate::dump) const DUMP: &str = "listenbrainz-dump-2593-20260712-000004-full";
pub(in crate::dump) const SIZE: u64 = 2048;
pub(in crate::dump) const STAMP_VALUE: &str = "20260712-000004";
const INSIDE: &str = "listenbrainz-listens-dump";

pub(in crate::dump) struct Planted {
	pub cache: PathBuf,
	pub root: PathBuf,
}

pub(in crate::dump) fn planted(tag: &str) -> Planted {
	let cache = scratch::of("listen", tag);
	let root = cache.join("dump");
	fs::create_dir_all(&root).unwrap();
	archived(
		&root,
		ARCHIVE,
		INSIDE,
		&[(STAMP, &format!("{STAMP_VALUE}\n")), ("0.parquet", "")],
	);

	Planted { cache, root }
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
