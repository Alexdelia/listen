use std::sync::Arc;

use listen_clock::Clock;
use listen_process::Run;
use ureq::Agent;

use crate::{endpoint::Endpoint, meta_brainz::Limiter};

use super::Suggest;

pub(crate) struct Reach<'reach> {
	pub agent: &'reach Agent,
	pub clock: &'reach Arc<dyn Clock>,
	pub endpoint: &'reach Endpoint,
	pub limiter: &'reach Limiter,
	pub run: &'reach dyn Run,
	pub suggest: &'reach dyn Suggest,
}
