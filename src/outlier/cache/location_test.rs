use std::path::Path;

use crate::outlier::cache::location::path;

#[test]
fn a_file_lives_under_its_subdirectory_of_the_cache_with_its_extension() {
	assert_eq!(
		path(Path::new("/cache"), "own", "rob", "json"),
		Path::new("/cache/own/rob.json")
	);
}

#[test]
fn a_name_with_a_dot_loses_what_follows_it_to_the_extension() {
	assert_eq!(
		path(Path::new("/cache"), "own", "rob.v2", "json"),
		Path::new("/cache/own/rob.json")
	);
}
