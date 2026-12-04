use std::{
	fs,
	path::{Path, PathBuf},
};

use crate::outlier::place::Place;

use super::scratch::Scratch;

pub(in crate::outlier) struct Ground {
	_scratch: Scratch,
	cache: PathBuf,
	declaration: PathBuf,
	recording: PathBuf,
}

impl Ground {
	pub(in crate::outlier) fn cache(&self) -> &Path {
		&self.cache
	}

	pub(in crate::outlier) fn declaration(&self) -> &Path {
		&self.declaration
	}

	pub(in crate::outlier) fn declare(&self, ron: &str) {
		fs::write(&self.declaration, ron).expect("the declaration is written");
	}

	pub(in crate::outlier) fn new(name: &str) -> Self {
		let scratch = Scratch::new(name);
		let cache = scratch.path().join("cache");
		let recording = scratch.path().join("recording");
		fs::create_dir_all(&cache).expect("the cache is created");
		fs::create_dir_all(&recording).expect("the recording directory is created");
		let declaration = scratch.path().join("listen.ron");
		fs::write(&declaration, "[]").expect("the declaration is written");

		Self {
			_scratch: scratch,
			cache,
			declaration,
			recording,
		}
	}

	pub(in crate::outlier) fn place(&self) -> Place<'_> {
		Place {
			cache: &self.cache,
			declaration: &self.declaration,
			recording: &self.recording,
		}
	}

	pub(in crate::outlier) fn recording(&self) -> &Path {
		&self.recording
	}
}
