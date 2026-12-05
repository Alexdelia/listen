use std::{
	env, fs,
	path::{Path, PathBuf},
	process,
};

pub(in crate::r#match) struct Scratch(PathBuf);

impl Scratch {
	pub(in crate::r#match) fn new(name: &str) -> Self {
		let dir = env::temp_dir().join(format!(
			"declarative_listen_match_{name}_{pid}",
			pid = process::id()
		));
		drop(fs::remove_dir_all(&dir));
		fs::create_dir_all(&dir).expect("scratch dir is created");

		Self(dir)
	}

	pub(in crate::r#match) fn path(&self) -> &Path {
		&self.0
	}
}

impl Drop for Scratch {
	fn drop(&mut self) {
		drop(fs::remove_dir_all(&self.0));
	}
}
