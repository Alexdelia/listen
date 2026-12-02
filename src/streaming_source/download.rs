use std::path::Path;

use miette::miette;

use super::{StreamingSource, run::run, soundcloud, yt_dlp};

impl StreamingSource {
	pub(crate) fn download<P>(&self, url: &str, path: P) -> miette::Result<()>
	where
		P: AsRef<Path>,
	{
		let path = path.as_ref();
		let mut command = match self {
			Self::SoundCloud => soundcloud::command(url, path)?,
			Self::YouTube | Self::YouTubeMusic | Self::Bandcamp => yt_dlp::command(url, path),
		};

		run(&mut command, url)?;

		if !path.exists() {
			return Err(miette!(
				"{downloader} exited successfully without downloading {url} to {path}",
				downloader = command.get_program().to_string_lossy(),
				path = path.to_string_lossy()
			));
		}

		Ok(())
	}
}
