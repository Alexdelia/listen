use super::{super::seed::Library, genre};

pub(super) fn read_genre(library: &Library) -> Vec<Vec<String>> {
	library
		.seed
		.iter()
		.map(|seed| genre::read(seed.mbid))
		.collect()
}
