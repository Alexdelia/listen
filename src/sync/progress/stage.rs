use super::count::Count;

pub(super) const SHOWN: [Stage; 7] = [
	Stage::Rating,
	Stage::Remove,
	Stage::Fetch,
	Stage::Download,
	Stage::Metadata,
	Stage::Gain,
	Stage::Playlist,
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Stage {
	Download,
	Fetch,
	Gain,
	Metadata,
	Playlist,
	Rating,
	Remove,
}

impl Stage {
	pub(super) const fn color(self) -> &'static str {
		match self {
			Self::Download => "cyan",
			Self::Fetch => "blue",
			Self::Gain => "white",
			Self::Metadata => "green",
			Self::Playlist => "magenta",
			Self::Rating => "yellow",
			Self::Remove => "red",
		}
	}

	pub(super) const fn title(self) -> &'static str {
		match self {
			Self::Download => "download",
			Self::Fetch => "fetch",
			Self::Gain => "gain",
			Self::Metadata => "metadata",
			Self::Playlist => "playlist",
			Self::Rating => "rating",
			Self::Remove => "remove",
		}
	}

	pub(super) const fn total(self, count: Count) -> usize {
		match self {
			Self::Download | Self::Fetch | Self::Metadata => count.fetch,
			Self::Gain => count.gain,
			Self::Playlist => count.playlist,
			Self::Rating => count.rating,
			Self::Remove => count.remove,
		}
	}
}
