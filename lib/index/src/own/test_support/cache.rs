use std::{fs, path::Path};

use crate::index::{self, test_support::meta};

use super::{listen::Listen, shard::plant};

pub(in crate::own) fn known(cache: &Path, name: &str, id: u32) {
	let dir = cache.join("listener");
	fs::create_dir_all(&dir).unwrap();
	fs::write(dir.join(format!("{name}.json")), format!("{{\"id\":{id}}}")).unwrap();
}

pub(in crate::own) fn indexed(cache: &Path) {
	let dir = index::dir(cache);
	fs::create_dir_all(&dir).unwrap();
	index::meta::write(&dir, &meta()).unwrap();
}

pub(in crate::own) fn unpacked(cache: &Path, stamp: &str, listen_list: &[Listen]) {
	let dir = cache.join("dump").join("listen");
	fs::create_dir_all(&dir).unwrap();
	fs::write(dir.join("TIMESTAMP"), format!("{stamp}\n")).unwrap();
	plant(&dir, listen_list);
}
