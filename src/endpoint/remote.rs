use listen_clock::Clock;
use ureq::Agent;

use crate::meta_brainz::Limiter;

use super::Endpoint;

pub(crate) struct Remote<'remote> {
	pub agent: &'remote Agent,
	pub clock: &'remote dyn Clock,
	pub endpoint: &'remote Endpoint,
	pub limiter: &'remote Limiter,
}
