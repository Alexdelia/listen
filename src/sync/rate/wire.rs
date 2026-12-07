use std::sync::Arc;

use listen_clock::Clock;
use ureq::Agent;

use crate::{
	endpoint::{Endpoint, Remote},
	meta_brainz::Limiter,
};

pub(in crate::sync) struct Wire {
	pub agent: Agent,
	pub clock: Arc<dyn Clock>,
	pub endpoint: Endpoint,
	pub limiter: Limiter,
}

impl Wire {
	pub(super) fn remote(&self) -> Remote<'_> {
		Remote {
			agent: &self.agent,
			clock: self.clock.as_ref(),
			endpoint: &self.endpoint,
			limiter: &self.limiter,
		}
	}
}
