use id3::{Tag, TagLike};

use crate::{declaration::Source, library};

const PLACEHOLDER: [&str; 4] = ["music", "other", "misc", "unknown"];
const ATTRIBUTE: char = ':';

pub(super) fn read(mbid: Source) -> Vec<String> {
	let Ok(tag) = Tag::read_from_path(library::recording::path(mbid)) else {
		return Vec::new();
	};

	tag.genres_parsed()
		.iter()
		.map(|genre| genre.trim().to_lowercase())
		.filter(|token| describes_a_genre(token))
		.collect()
}

pub(super) fn describes_a_genre(token: &str) -> bool {
	!token.is_empty() && !token.contains(ATTRIBUTE) && !PLACEHOLDER.contains(&token)
}
