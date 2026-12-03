use std::{
	fs,
	path::{Path, PathBuf},
};

use crate::test_support::{
	clock::fixed,
	listen_dump::{declaration, whole},
	scratch,
};

use super::{
	super::super::{
		build,
		index::{self, Meta},
	},
	window::BUILT,
};

pub(in crate::absorb) fn built(name: &str) -> (PathBuf, PathBuf, Meta) {
	let dir = scratch::of("absorb", name);
	let meta = built_in(&dir);

	(dir.clone(), index::dir(&dir), meta)
}

pub(crate) fn built_in(dir: &Path) -> Meta {
	let index = index::dir(dir);
	fs::create_dir_all(&index).unwrap();

	build::run(
		&index,
		&whole(dir, BUILT),
		&declaration(),
		None,
		&fixed(),
		false,
		&mut Vec::new(),
	)
	.unwrap();

	index::meta::read(&index).unwrap()
}
