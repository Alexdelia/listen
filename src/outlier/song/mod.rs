mod artist;
mod title;
mod word;

use artist::{Artist, artists, compatible};
use title::stripped;
use word::normalize;

#[derive(PartialEq, Eq, PartialOrd, Ord, Clone, Copy, Debug)]
pub(super) enum Match {
	Stripped,
	Exact,
}

pub(super) struct Song {
	title: String,
	stripped: String,
	artist: Vec<Artist>,
}

impl Song {
	pub(super) fn new(title: &str, artist: &str) -> Self {
		Self {
			title: normalize(title),
			stripped: stripped(title),
			artist: artists(artist),
		}
	}

	pub(super) fn matches(&self, other: &Self) -> Option<Match> {
		let title = if self.same_title(other) {
			Match::Exact
		} else if self.same_stripped_title(other) {
			Match::Stripped
		} else {
			return None;
		};

		compatible(&self.artist, &other.artist, title).then_some(title)
	}

	pub(super) fn same_title(&self, other: &Self) -> bool {
		!self.title.is_empty() && self.title == other.title
	}

	pub(super) fn same_stripped_title(&self, other: &Self) -> bool {
		!self.stripped.is_empty() && self.stripped == other.stripped
	}
}
