use std::{
	env, fs,
	path::{Path, PathBuf},
	process,
};

pub(crate) struct Scratch(PathBuf);

impl Scratch {
	pub(crate) fn new(name: &str) -> Self {
		let dir = env::temp_dir().join(format!(
			"declarative_listen_{name}_{pid}",
			pid = process::id()
		));
		drop(fs::remove_dir_all(&dir));
		fs::create_dir_all(&dir).expect("scratch dir is created");

		Self(dir)
	}

	pub(crate) fn path(&self) -> &Path {
		&self.0
	}
}

impl Drop for Scratch {
	fn drop(&mut self) {
		drop(fs::remove_dir_all(&self.0));
	}
}
