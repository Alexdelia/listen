use ureq::{Body, RequestBuilder, http::Response, typestate::WithBody};

use crate::{
	endpoint::Remote,
	meta_brainz::{self, Sent},
};

type Build<'build> =
	&'build dyn Fn(RequestBuilder<WithBody>) -> Result<Response<Body>, ureq::Error>;

pub(super) fn post(
	remote: &Remote<'_>,
	url: &str,
	send: Build<'_>,
	failure: &str,
) -> miette::Result<Sent> {
	meta_brainz::send(
		remote.clock,
		remote.limiter,
		url,
		&|| send(remote.agent.post(url)),
		failure,
	)
}

pub(crate) fn post_once(
	remote: &Remote<'_>,
	url: &str,
	send: Build<'_>,
	failure: &str,
) -> miette::Result<Sent> {
	meta_brainz::send_once(
		remote.clock,
		remote.limiter,
		url,
		&|| send(remote.agent.post(url)),
		failure,
	)
}
