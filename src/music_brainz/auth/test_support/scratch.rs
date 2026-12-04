use std::{
	env, fs,
	path::{Path, PathBuf},
	process,
};

pub(in crate::music_brainz::auth) struct Scratch(PathBuf);

impl Scratch {
	pub(in crate::music_brainz::auth) fn new(name: &str) -> Self {
		let dir = env::temp_dir().join(format!(
			"declarative_listen_auth_{name}_{pid}",
			pid = process::id()
		));
		drop(fs::remove_dir_all(&dir));
		fs::create_dir_all(&dir).expect("scratch dir is created");

		Self(dir)
	}

	pub(in crate::music_brainz::auth) fn path(&self) -> &Path {
		&self.0
	}
}

impl Drop for Scratch {
	fn drop(&mut self) {
		drop(fs::remove_dir_all(&self.0));
	}
}
