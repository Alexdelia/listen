use std::{
	fs,
	path::{Path, PathBuf},
};

use crate::test_support::{clock::fixed, scratch};

use super::{
	super::super::{
		build, dump,
		index::{self, Meta},
	},
	listen::{DECLARED, OTHER_RECORDING, OWN, POOL_USER, POOLED, SHARED, declaration, listen},
	shard::shard,
	window::BUILT,
};

pub(in crate::absorb) fn built(name: &str) -> (PathBuf, PathBuf, Meta) {
	let dir = scratch::of("absorb", name);
	let index = dir.join("index");
	fs::create_dir_all(&index).unwrap();

	build::run(
		&index,
		&full_dump(&dir),
		&declaration(),
		None,
		&fixed(),
		false,
		&mut Vec::new(),
	)
	.unwrap();
	let meta = index::meta::read(&index).unwrap();

	(dir, index, meta)
}

fn full_dump(dir: &Path) -> dump::Listen {
	let mut row = Vec::new();
	for recording in 0..DECLARED {
		row.push(listen(OWN, recording, 5));
	}
	for recording in DECLARED..DECLARED + OTHER_RECORDING {
		row.push(listen(OWN, recording, 3));
	}
	for user in POOLED..POOLED + POOL_USER {
		for recording in 0..SHARED {
			row.push(listen(user, recording, 4));
		}
		for recording in DECLARED..DECLARED + OTHER_RECORDING {
			row.push(listen(user, recording, 3));
		}
	}

	let into = dir.join("listen");
	shard(&into, &row);

	dump::Listen {
		dir: into,
		name: BUILT.to_owned(),
	}
}
