use std::{
	fs,
	path::{Path, PathBuf},
};

use crate::recommend::place::Place;

use super::{
	disk_index::{bare_index, standing_index},
	scratch::Scratch,
};

pub(in crate::recommend) struct Ground {
	cache: PathBuf,
	declaration: PathBuf,
	recording: PathBuf,
	scratch: Scratch,
}

impl Ground {
	pub(in crate::recommend) fn bare_index(&self) {
		bare_index(&self.cache);
	}

	pub(in crate::recommend) fn cache(&self) -> &Path {
		&self.cache
	}

	pub(in crate::recommend) fn declaration(&self) -> &Path {
		&self.declaration
	}

	pub(in crate::recommend) fn declare(&self, ron: &str) {
		fs::write(&self.declaration, ron).expect("the declaration is written");
	}

	pub(in crate::recommend) fn new(name: &str) -> Self {
		let scratch = Scratch::new(name);
		let cache = scratch.path().join("cache");
		let recording = scratch.path().join("recording");
		fs::create_dir_all(&cache).expect("the cache is created");
		fs::create_dir_all(&recording).expect("the recording directory is created");
		let declaration = scratch.path().join("listen.ron");
		fs::write(&declaration, "[]").expect("the declaration is written");

		Self {
			cache,
			declaration,
			recording,
			scratch,
		}
	}

	pub(in crate::recommend) fn place(&self) -> Place<'_> {
		Place {
			cache: &self.cache,
			declaration: &self.declaration,
			recording: &self.recording,
		}
	}

	pub(in crate::recommend) fn scratch(&self) -> &Path {
		self.scratch.path()
	}

	pub(in crate::recommend) fn standing_index(&self) {
		standing_index(&self.cache);
	}
}
