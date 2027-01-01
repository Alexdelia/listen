use std::{fs, path::PathBuf};

use listen_cache::text;
use listen_process::Run;
use miette::{IntoDiagnostic as _, WrapErr as _, miette};

use crate::{declaration::Source, streaming_source::StreamingSource};

use super::{Prefetch, removal::remove_if_present};

pub(super) fn fetch(
	prefetch: &Prefetch,
	source: Source,
	url: &str,
	runner: &dyn Run,
	client_id: &dyn Fn() -> miette::Result<String>,
) -> miette::Result<PathBuf> {
	let complete = prefetch.complete(source);
	let origin = prefetch.origin(source);
	if complete.exists() && text::read(&origin)?.as_deref() == Some(url) {
		return Ok(complete);
	}

	let streaming = url
		.parse::<StreamingSource>()
		.map_err(|error| miette!("cannot prefetch {url}: {error}"))?;

	let partial = prefetch.partial(source);
	listen_cache::prepare(&partial)?;
	remove_if_present(&partial)?;

	streaming.download(runner, client_id(), url, &partial)?;

	remove_if_present(&origin)?;
	fs::rename(&partial, &complete)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot move into {}", complete.display()))?;

	text::write(&origin, url).map(|()| complete)
}
