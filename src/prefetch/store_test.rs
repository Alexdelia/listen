use std::path::Path;

use crate::prefetch::Prefetch;

#[test]
fn a_prefetch_in_a_cache_keeps_its_own_dir_under_the_cache_root() {
	assert_eq!(
		Prefetch::in_cache(Path::new("/scratch/cache")).dir,
		Path::new("/scratch/cache/prefetch")
	);
}
