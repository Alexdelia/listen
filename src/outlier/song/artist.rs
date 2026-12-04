use super::{Match, word::normalize};

const ARTIST_SEPARATOR: [&str; 14] = [
	"&", "/", ";", ",", "+", ":", "、", "×", " feat. ", " feat ", " ft. ", " ft ", " x ", " with ",
];

pub(super) struct Artist {
	concat: String,
	latin: bool,
	other: bool,
}

impl Artist {
	fn new(name: &str) -> Self {
		Self {
			concat: name.replace(' ', ""),
			latin: name.chars().any(|each| each.is_ascii_alphabetic()),
			other: name
				.chars()
				.any(|each| each.is_alphabetic() && !each.is_ascii()),
		}
	}

	fn same(&self, other: &Self) -> bool {
		self.concat == other.concat
	}

	const fn script_comparable(&self, other: &Self) -> bool {
		(self.latin && other.latin) || (self.other && other.other)
	}
}

pub(super) fn artists(artist: &str) -> Vec<Artist> {
	let mut split = artist.to_lowercase();
	for separator in ARTIST_SEPARATOR {
		split = split.replace(separator, "\n");
	}

	split
		.split('\n')
		.map(normalize)
		.filter(|name| !name.is_empty())
		.map(|name| Artist::new(&name))
		.collect()
}

pub(super) fn compatible(first: &[Artist], second: &[Artist], title: Match) -> bool {
	if first.is_empty() || second.is_empty() {
		return true;
	}

	if first
		.iter()
		.any(|left| second.iter().any(|right| left.same(right)))
	{
		return true;
	}

	title == Match::Exact
		&& !first
			.iter()
			.any(|left| second.iter().any(|right| left.script_comparable(right)))
}
