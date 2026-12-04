use std::{fs, path::PathBuf};

use listen_cache::text;
use miette::{IntoDiagnostic, WrapErr, miette};

use crate::{
	declaration::Source,
	env::{self, Var},
	streaming_source::StreamingSource,
};

use super::Prefetch;

impl Prefetch {
	pub(crate) fn fetch(&self, source: Source, url: &str) -> miette::Result<PathBuf> {
		let complete = self.complete(source);
		let origin = self.origin(source);
		if complete.exists() && text::read(&origin)?.as_deref() == Some(url) {
			return Ok(complete);
		}

		let streaming =
			StreamingSource::try_from(url).map_err(|e| miette!("cannot prefetch {url}: {e}"))?;

		let partial = self.partial(source);
		listen_cache::prepare(&partial)?;
		if partial.exists() {
			fs::remove_file(&partial)
				.into_diagnostic()
				.wrap_err_with(|| format!("cannot remove {}", partial.display()))?;
		}

		streaming.download(
			&listen_process::System,
			env::get(Var::SoundcloudClientId),
			url,
			&partial,
		)?;

		if origin.exists() {
			fs::remove_file(&origin)
				.into_diagnostic()
				.wrap_err_with(|| format!("cannot remove {}", origin.display()))?;
		}
		fs::rename(&partial, &complete)
			.into_diagnostic()
			.wrap_err_with(|| format!("cannot move into {}", complete.display()))?;
		text::write(&origin, url)?;

		Ok(complete)
	}
}
