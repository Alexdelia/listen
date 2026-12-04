use std::sync::Arc;

use listen_clock::Clock;
use ureq::Agent;

use crate::{
	endpoint::{Endpoint, Remote},
	meta_brainz::Limiter,
};

use super::{super::feed::Feed, cursor::Cursor, fetch, payload};

pub(in crate::recommend) fn feed(
	username: String,
	agent: Agent,
	clock: Arc<dyn Clock>,
	endpoint: Endpoint,
	limiter: Limiter,
) -> impl Feed {
	Cursor::new(move |offset| {
		let remote = Remote {
			agent: &agent,
			clock: clock.as_ref(),
			endpoint: &endpoint,
			limiter: &limiter,
		};

		payload::page(&fetch::recording(&remote, &username, offset)?, offset)
	})
}
