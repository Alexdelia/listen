use std::fs;

use crate::{outlier::cache::undeclared::write, test_support::Scratch};

#[test]
fn the_undeclared_listen_is_written_as_a_csv_under_the_cache_and_its_path_given_back() {
	let scratch = Scratch::new("cache_undeclared_written");

	let path = write(scratch.path(), "rob", "mbid,listen\n").unwrap();

	assert_eq!(path, scratch.path().join("undeclared").join("rob.csv"));
	assert_eq!(fs::read_to_string(path).unwrap(), "mbid,listen\n");
}

#[test]
fn an_undeclared_listen_that_cannot_be_written_names_its_path() {
	let scratch = Scratch::new("cache_undeclared_unwritable");
	let path = scratch.path().join("undeclared").join("rob.csv");
	fs::create_dir_all(&path).unwrap();

	let error = write(scratch.path(), "rob", "x").unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot write {}", path.display())
	);
}
