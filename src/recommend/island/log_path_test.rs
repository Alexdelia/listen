use std::path::Path;

use crate::recommend::island::log_path::log_path;

#[test]
fn the_log_path_lies_under_the_cache_root_it_is_given() {
	assert_eq!(
		log_path(Path::new("/cache/root")),
		Path::new("/cache/root/recommended.jsonl")
	);
}
