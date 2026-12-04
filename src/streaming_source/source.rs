use std::path::Path;

use listen_process::Run;

use super::{bandcamp, download::download};

pub(crate) enum StreamingSource {
	Bandcamp,
	SoundCloud,
	YouTube,
	YouTubeMusic,
}

impl StreamingSource {
	pub(crate) fn base_url(&self) -> String {
		format!("https://{host}", host = self.host())
	}

	pub(crate) fn download(
		&self,
		runner: &dyn Run,
		client_id: miette::Result<String>,
		url: &str,
		path: &Path,
	) -> miette::Result<()> {
		download(self, runner, client_id, url, path)
	}

	pub(crate) const fn host(&self) -> &'static str {
		match *self {
			Self::Bandcamp => bandcamp::HOST,
			Self::SoundCloud => "soundcloud.com",
			Self::YouTube => "www.youtube.com",
			Self::YouTubeMusic => "music.youtube.com",
		}
	}

	pub(crate) const fn priority(&self) -> u8 {
		match *self {
			Self::Bandcamp => 2,
			Self::SoundCloud => 0,
			Self::YouTube => 3,
			Self::YouTubeMusic => 1,
		}
	}
}
