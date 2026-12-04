use std::path::Path;

use crate::library::recording;

use super::{super::seed::Library, genre};

pub(super) fn read_genre(library: &Library) -> Vec<Vec<String>> {
	library
		.seed
		.iter()
		.map(|seed| genre::read(Path::new(recording::DIR), seed.mbid))
		.collect()
}
