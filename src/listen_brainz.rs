use miette::miette;

use crate::{
	endpoint::Remote,
	meta_brainz::{self, Sent},
};

pub(crate) fn get(remote: &Remote<'_>, path: &str, failure: &str) -> miette::Result<Sent> {
	let url = url(remote, path);

	answered(
		meta_brainz::send(
			remote.clock,
			remote.limiter,
			&url,
			&|| remote.agent.get(&url).call(),
			failure,
		)?,
		failure,
	)
}

pub(crate) fn post(
	remote: &Remote<'_>,
	path: &str,
	body: &serde_json::Value,
	failure: &str,
) -> miette::Result<Sent> {
	let url = url(remote, path);

	answered(
		meta_brainz::send(
			remote.clock,
			remote.limiter,
			&url,
			&|| remote.agent.post(&url).send_json(body),
			failure,
		)?,
		failure,
	)
}

fn answered(sent: Sent, failure: &str) -> miette::Result<Sent> {
	if sent.status.is_client_error() || sent.status.is_server_error() {
		return Err(miette!(
			"{failure}\n{status}\n{body}",
			status = sent.status,
			body = sent.body
		));
	}

	Ok(sent)
}

fn url(remote: &Remote<'_>, path: &str) -> String {
	format!("{api}/{path}", api = remote.endpoint.listenbrainz_api)
}
