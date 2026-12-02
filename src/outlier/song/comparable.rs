use super::{
	artist::{Artist, artists, compatible},
	similarity::Match,
	title::stripped,
	word::normalize,
};

pub(in crate::outlier) struct Song {
	title: String,
	stripped: String,
	artist: Vec<Artist>,
}

impl Song {
	pub(in crate::outlier) fn new(title: &str, artist: &str) -> Self {
		Self {
			title: normalize(title),
			stripped: stripped(title),
			artist: artists(artist),
		}
	}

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

	pub(in crate::outlier) fn same_title(&self, other: &Self) -> bool {
		!self.title.is_empty() && self.title == other.title
	}

	pub(in crate::outlier) fn same_stripped_title(&self, other: &Self) -> bool {
		!self.stripped.is_empty() && self.stripped == other.stripped
	}
}
