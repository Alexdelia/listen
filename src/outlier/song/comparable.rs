use super::{
	artist::{Artist, artists, compatible},
	similarity::Match,
	title::stripped,
	word::normalize,
};

pub(in crate::outlier) struct Song {
	artist: Vec<Artist>,
	stripped: String,
	title: String,
}

impl Song {
	pub(in crate::outlier) fn matches(&self, other: &Self) -> Option<Match> {
		let title = if self.same_title(other) {
			Match::Exact
		} else if self.same_stripped_title(other) {
			Match::Stripped
		} else {
			return None;
		};

		compatible(&self.artist, &other.artist, title).then_some(title)
	}

	pub(in crate::outlier) fn new(title: &str, artist: &str) -> Self {
		Self {
			artist: artists(artist),
			stripped: stripped(title),
			title: normalize(title),
		}
	}

	pub(in crate::outlier) fn same_stripped_title(&self, other: &Self) -> bool {
		!self.stripped.is_empty() && self.stripped == other.stripped
	}

	pub(in crate::outlier) fn same_title(&self, other: &Self) -> bool {
		!self.title.is_empty() && self.title == other.title
	}
}
