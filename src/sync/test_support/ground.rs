use std::{
	fs,
	path::{Path, PathBuf},
};

use crate::{
	sync::{filter::LibraryDir, place::Place},
	test_support::Scratch,
};

type CacheRoot = dyn Fn() -> miette::Result<PathBuf>;

pub(in crate::sync) struct Ground {
	_scratch: Scratch,
	cache: PathBuf,
	cache_root: Box<CacheRoot>,
	declaration: PathBuf,
	playlist: PathBuf,
	recording: PathBuf,
}

impl Ground {
	pub(in crate::sync) fn cache(&self) -> &Path {
		&self.cache
	}

	pub(in crate::sync) fn declare(&self, text: &str) {
		fs::write(&self.declaration, text).expect("the declaration is written");
	}

	pub(in crate::sync) fn new(name: &str) -> Self {
		let scratch = Scratch::new(name);
		let cache = scratch.path().join("cache");
		let root = cache.clone();
		let ground = Self {
			cache,
			cache_root: Box::new(move || Ok(root.clone())),
			declaration: scratch.path().join("listen.ron"),
			playlist: scratch.path().join("playlist"),
			recording: scratch.path().join("recording"),
			_scratch: scratch,
		};
		fs::create_dir_all(&ground.cache).expect("the cache is created");
		fs::create_dir_all(&ground.recording).expect("the library is created");

		ground
	}

	pub(in crate::sync) fn place(&self) -> Place<'_> {
		self.place_with(&*self.cache_root)
	}

	pub(in crate::sync) fn place_with<'ground>(
		&'ground self,
		cache: &'ground CacheRoot,
	) -> Place<'ground> {
		Place {
			cache,
			declaration: &self.declaration,
			library: LibraryDir {
				playlist: &self.playlist,
				recording: &self.recording,
			},
		}
	}

	pub(in crate::sync) fn playlist(&self) -> &Path {
		&self.playlist
	}

	pub(in crate::sync) fn recording(&self) -> &Path {
		&self.recording
	}
}
