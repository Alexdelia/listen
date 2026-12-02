use super::bandcamp;

pub(crate) enum StreamingSource {
	SoundCloud,
	YouTube,
	YouTubeMusic,
	Bandcamp,
}

impl StreamingSource {
	pub(crate) const fn host(&self) -> &'static str {
		match self {
			Self::SoundCloud => "soundcloud.com",
			Self::YouTube => "www.youtube.com",
			Self::YouTubeMusic => "music.youtube.com",
			Self::Bandcamp => bandcamp::HOST,
		}
	}

	pub(crate) fn base_url(&self) -> String {
		format!("https://{host}", host = self.host())
	}

	pub(crate) const fn priority(&self) -> u8 {
		match self {
			Self::SoundCloud => 0,
			Self::YouTubeMusic => 1,
			Self::Bandcamp => 2,
			Self::YouTube => 3,
		}
	}
}
