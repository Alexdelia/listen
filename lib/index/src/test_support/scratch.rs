use std::{
	env, fs,
	io::{Error, ErrorKind},
	path::PathBuf,
};

pub(crate) fn of(prefix: &str, name: &str) -> PathBuf {
	let dir = env::temp_dir().join(format!("declarative_listen_{prefix}_{name}"));

	fs::remove_dir_all(&dir)
		.or_else(not_found_is_clean)
		.expect("a scratch directory is cleared before it is used");
	fs::create_dir_all(&dir).expect("a scratch directory can be created");

	dir
}

pub(super) fn not_found_is_clean(error: Error) -> Result<(), Error> {
	if error.kind() == ErrorKind::NotFound {
		return Ok(());
	}

	Err(error)
}
