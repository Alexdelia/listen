use std::{
	collections::HashSet,
	fs,
	path::{Path, PathBuf},
	time::{Duration, SystemTime},
};

use listen_cache::text;
use listen_clock::Clock;
use miette::{IntoDiagnostic as _, WrapErr as _};
use ureq::Agent;

use crate::endpoint::Endpoint;

const PATH: &str = "/ws/2/genre/all?fmt=txt";
const STALE_AFTER: Duration = Duration::from_hours(30 * 24);

pub(super) fn load(
	cache_root: &Path,
	agent: &Agent,
	endpoint: &Endpoint,
	clock: &dyn Clock,
) -> miette::Result<HashSet<String>> {
	let path = cached_at(cache_root);

	let cached = text::read(&path)?;
	if let Some(listed) = cached.as_ref()
		&& !stale(&path, clock.system())
	{
		return Ok(names(listed));
	}

	match fetch(agent, &url(endpoint)) {
		Ok(fetched) => text::write(&path, &fetched).map(|()| names(&fetched)),
		Err(error) => cached.map(|listed| names(&listed)).ok_or(error),
	}
}

pub(super) fn cached_at(cache_root: &Path) -> PathBuf {
	cache_root.join("genre").join("all").with_extension("txt")
}

pub(super) fn url(endpoint: &Endpoint) -> String {
	format!("{web}{PATH}", web = endpoint.musicbrainz_web)
}

fn stale(path: &Path, now: SystemTime) -> bool {
	fs::metadata(path)
		.and_then(|metadata| metadata.modified())
		.ok()
		.and_then(|modified| now.duration_since(modified).ok())
		.is_none_or(|age| age > STALE_AFTER)
}

fn fetch(agent: &Agent, url: &str) -> miette::Result<String> {
	agent
		.get(url)
		.call()
		.into_diagnostic()
		.wrap_err_with(|| format!("failed to fetch {url}"))?
		.body_mut()
		.read_to_string()
		.into_diagnostic()
		.wrap_err_with(|| format!("failed to read {url}"))
}

pub(super) fn names(listed: &str) -> HashSet<String> {
	listed
		.lines()
		.map(|line| line.trim().to_lowercase())
		.filter(|name| !name.is_empty())
		.collect()
}
