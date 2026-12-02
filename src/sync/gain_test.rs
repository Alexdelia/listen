use std::path::Path;

use crate::sync::gain::hidden_sibling;

#[test]
fn the_copy_rsgain_works_on_is_hidden_beside_the_recording() {
	assert_eq!(
		hidden_sibling(Path::new(
			"./output/recording/9ccc0dc3-f639-4525-8b5b-9fdbca7b3f05.mp3"
		))
		.unwrap(),
		Path::new("./output/recording/.9ccc0dc3-f639-4525-8b5b-9fdbca7b3f05.mp3")
	);
}
