use std::path::Path;

use crate::index::dir;

#[test]
fn the_index_lives_in_a_directory_of_the_cache() {
	assert_eq!(
		dir(Path::new("/cache/root")),
		Path::new("/cache/root/index")
	);
}
