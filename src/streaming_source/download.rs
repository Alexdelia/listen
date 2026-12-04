use std::path::Path;

use listen_process::{Run, Stream};
use miette::miette;

use super::{StreamingSource, run::run, soundcloud, yt_dlp};

pub(super) fn download(
	source: &StreamingSource,
	runner: &dyn Run,
	client_id: miette::Result<String>,
	url: &str,
	path: &Path,
) -> miette::Result<()> {
	let call = match *source {
		StreamingSource::SoundCloud => soundcloud::command(client_id, url, path)?,
		StreamingSource::Bandcamp | StreamingSource::YouTube | StreamingSource::YouTubeMusic => {
			yt_dlp::command(url, path)
		}
	}
	.stdout(Stream::Piped)
	.stderr(Stream::Piped);

	run(runner, &call, url)?;

	if !path.exists() {
		return Err(miette!(
			"{downloader} exited successfully without downloading {url} to {path}",
			downloader = call.program().to_string_lossy(),
			path = path.to_string_lossy()
		));
	}

	Ok(())
}
