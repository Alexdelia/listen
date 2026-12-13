use std::{fs, path::PathBuf};

use listen_process::test_support::Reply;

use crate::{
	dump::test_support::Served,
	test_support::{
		reply::{printed, spawned},
		scratch,
	},
};

pub(in crate::dump) const DUMP: &str = "20260101-000000";
pub(in crate::dump) const ARCHIVE: &str = "mbdump.tar.bz2";
pub(in crate::dump) const ARCHIVE_BODY: &[u8] = b"a bzip2 archive";
const SIZE: u64 = 15;
const ARTIST: &str = "11111111-1111-1111-1111-111111111111";
const OTHER: &str = "22222222-2222-2222-2222-222222222222";

pub(in crate::dump) struct Staged {
	pub cache: PathBuf,
	pub link: PathBuf,
	pub root: PathBuf,
}

impl Staged {
	pub(in crate::dump) fn served(&self) -> Served {
		let from = self.root.join("from");
		fs::create_dir_all(&from).unwrap();
		fs::rename(self.root.join(ARCHIVE), from.join(ARCHIVE)).unwrap();

		Served::of_dir(&from)
	}
}

pub(in crate::dump) fn staged(tag: &str) -> Staged {
	let cache = scratch::of("music_brainz", tag);
	let root = cache.join("dump");
	let table = root.join("mb");
	fs::create_dir_all(&table).unwrap();
	fs::write(root.join("LATEST"), format!("{DUMP}\n")).unwrap();
	fs::write(root.join(ARCHIVE), ARCHIVE_BODY).unwrap();
	fs::write(root.join("SHA256SUMS"), "0123  mbdump.tar.bz2\n").unwrap();
	fs::write(table.join("artist"), format!("1\t{ARTIST}\n2\t{OTHER}\n")).unwrap();
	fs::write(table.join("l_artist_artist"), "7\t3\t1\t2\n").unwrap();

	Staged {
		link: cache.join("artist_link.parquet"),
		cache,
		root,
	}
}

pub(in crate::dump) fn reply_list() -> Vec<Reply> {
	vec![
		printed(""),
		printed(&format!(
			"-rw-r--r-- {SIZE} 2026/01/01 00:00:00 mbdump.tar.bz2\n-rw-r--r-- 9 2026/01/01 00:00:00 mbdump-derived.tar.bz2\n"
		)),
		printed(""),
		printed("mbdump.tar.bz2: OK\n"),
		spawned(0, "", ""),
	]
}
