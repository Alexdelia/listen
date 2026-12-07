use std::{env, fs};

use super::Prefetch;

pub(super) fn scratch(name: &str) -> Prefetch {
	let dir = env::temp_dir().join(format!("declarative_listen_prefetch_{name}"));
	drop(fs::remove_dir_all(&dir));

	Prefetch::at(dir)
}
