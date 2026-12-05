use miette::{IntoDiagnostic as _, WrapErr as _};
use ureq::Agent;

use crate::endpoint::Endpoint;

use super::link;

const CANONICAL: &str = "<link rel=\"canonical\" href=\"";
const CANONICAL_CLOSE: char = '"';

pub(super) fn resolve(
	agent: &Agent,
	endpoint: &Endpoint,
	id: &str,
) -> miette::Result<Option<String>> {
	let url = format!("{base_url}/watch?v={id}", base_url = endpoint.youtube_music);

	let body = agent
		.get(&url)
		.call()
		.into_diagnostic()
		.wrap_err_with(|| format!("failed to fetch {url}"))?
		.body_mut()
		.read_to_string()
		.into_diagnostic()
		.wrap_err_with(|| format!("failed to read {url}"))?;

	Ok(canonical(&body).filter(|replacement| replacement != id))
}

pub(super) fn canonical(body: &str) -> Option<String> {
	let (_, opened) = body.split_once(CANONICAL)?;
	let (href, _) = opened.split_once(CANONICAL_CLOSE)?;

	link::video_id(href)
}
