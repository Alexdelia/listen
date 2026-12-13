use std::{fs, io::Write as _, path::Path};

use listen_process::test_support::Reply;

use crate::test_support::{archive::packed, listen_dump::whole, reply::printed};

pub(crate) const ARCHIVE: &str = "listens.tar";
pub(crate) const DUMP: &str = "listenbrainz-dump-2593-20260712-000004-full";
pub(crate) const NEWER: &str = "listenbrainz-dump-2700-20261001-000004-full";
pub(crate) const NEWER_STAMP: &str = "20261001-000004";
pub(crate) const SIZE: u64 = 1 << 20;

pub(crate) const CHECKSUM: &str = "listens.tar.sha256";
const INSIDE: &str = "listenbrainz-listens-dump";

pub(crate) fn planted(cache: &Path, stamp: &str) {
	let root = cache.join("dump");
	fs::create_dir_all(&root).unwrap();
	let dump = whole(&cache.join("from"), stamp);
	fs::write(dump.dir.join("TIMESTAMP"), format!("{stamp}\n")).unwrap();

	packed(&root, ARCHIVE, INSIDE, &dump.dir);
	pad(&root.join(ARCHIVE));
	fs::write(root.join(CHECKSUM), format!("0123  {ARCHIVE}\n")).unwrap();
}

pub(crate) fn published_reply(name_list: &[&str]) -> Reply {
	printed(
		&name_list
			.iter()
			.map(|name| format!("drwxr-xr-x 4,096 2026/07/12 00:00:04 {name}\n"))
			.collect::<Vec<_>>()
			.concat(),
	)
}

pub(crate) fn fetch_reply_list() -> Vec<Reply> {
	vec![
		printed(&format!(
			"-rw-r--r-- {SIZE} 2026/07/12 00:00:04 {ARCHIVE}\n-rw-r--r-- 9 2026/07/12 00:00:04 notes.txt\n"
		)),
		printed(""),
		printed(&format!("{ARCHIVE}: OK\n")),
	]
}

fn pad(archive: &Path) {
	let held = fs::metadata(archive).unwrap().len();
	let room = SIZE
		.checked_sub(held)
		.expect("the staged dump is smaller than its listing");
	let zeros = vec![0_u8; usize::try_from(room).unwrap()];
	let mut file = fs::OpenOptions::new().append(true).open(archive).unwrap();

	file.write_all(&zeros).unwrap();
}
