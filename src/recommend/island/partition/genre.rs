use std::path::Path;

use id3::{Tag, TagLike as _};

use crate::{declaration::Source, library::recording};

const PLACEHOLDER: [&str; 4] = ["music", "other", "misc", "unknown"];
const ATTRIBUTE: char = ':';

pub(super) fn read(directory: &Path, mbid: Source) -> Vec<String> {
	Tag::read_from_path(
		directory
			.join(mbid.to_string())
			.with_extension(recording::EXT),
	)
	.ok()
	.as_ref()
	.map_or_default(genre_of)
}

pub(super) fn genre_of(tag: &Tag) -> Vec<String> {
	tag.genres_parsed()
		.iter()
		.map(|genre| genre.trim().to_lowercase())
		.filter(|token| describes_a_genre(token))
		.collect()
}

pub(super) fn describes_a_genre(token: &str) -> bool {
	!token.is_empty() && !token.contains(ATTRIBUTE) && !PLACEHOLDER.contains(&token)
}
