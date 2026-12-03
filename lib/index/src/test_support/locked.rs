use std::{
	fs::{self, Permissions},
	os::unix::fs::PermissionsExt as _,
	path::{Path, PathBuf},
};

const READ_ONLY: u32 = 0o500;
const NO_LISTING: u32 = 0o300;
const OPEN: u32 = 0o700;

#[derive(Debug)]
pub(crate) struct Locked {
	dir: PathBuf,
}

impl Locked {
	pub(crate) fn new(dir: &Path) -> Self {
		Self::with_mode(dir, READ_ONLY)
	}

	pub(crate) fn unreadable(dir: &Path) -> Self {
		Self::with_mode(dir, NO_LISTING)
	}

	fn with_mode(dir: &Path, mode: u32) -> Self {
		set(dir, mode);

		Self {
			dir: dir.to_path_buf(),
		}
	}
}

impl Drop for Locked {
	fn drop(&mut self) {
		set(&self.dir, OPEN);
	}
}

fn set(dir: &Path, mode: u32) {
	fs::set_permissions(dir, Permissions::from_mode(mode))
		.expect("a scratch directory can change its permissions");
}
