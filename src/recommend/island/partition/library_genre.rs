use std::path::Path;

use super::{super::seed::Library, genre};

pub(super) fn read_genre(library: &Library, recording: &Path) -> Vec<Vec<String>> {
	library
		.seed
		.iter()
		.map(|seed| genre::read(recording, seed.mbid))
		.collect()
}
