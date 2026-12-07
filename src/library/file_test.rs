use std::{env, fs, path::PathBuf};

use crate::library::file::{listed, with_extension};

fn scratch(name: &str) -> PathBuf {
	let dir = env::temp_dir().join(format!("declarative_listen_library_file_{name}"));
	drop(fs::remove_dir_all(&dir));
	fs::create_dir_all(&dir).unwrap();

	dir
}

#[test]
fn only_files_carrying_the_extension_are_named_by_their_stem() {
	let dir = scratch("extension");
	fs::write(dir.join("kept.mp3"), b"mp3").unwrap();
	fs::write(dir.join("cover.jpg"), b"jpg").unwrap();
	fs::write(dir.join("bare"), b"bare").unwrap();
	fs::create_dir_all(dir.join("folder.mp3")).unwrap();

	let named = with_extension(&dir, "mp3").unwrap();

	assert_eq!(
		named
			.iter()
			.map(|found| found.stem.as_str())
			.collect::<Vec<_>>(),
		["kept"]
	);
	assert_eq!(named[0].path, dir.join("kept.mp3"));
	drop(fs::remove_dir_all(&dir));
}

#[test]
fn a_dir_that_cannot_be_listed_is_an_error_naming_it() {
	let missing = env::temp_dir().join("declarative_listen_library_file_never_created");

	assert_eq!(
		listed(&missing).unwrap_err().to_string(),
		format!("cannot list {}", missing.display())
	);
}
