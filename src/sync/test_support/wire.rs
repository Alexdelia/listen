use std::sync::Arc;

use listen_clock::{Clock, test_support::Manual};

use crate::{endpoint::test_support::Local, sync::rate::Wire};

pub(in crate::sync) fn wire(local: &Local) -> Wire {
	let clock: Arc<dyn Clock> = Arc::<Manual>::clone(&local.clock);

	Wire {
		agent: local.agent.clone(),
		clock,
		endpoint: local.endpoint.clone(),
		limiter: Arc::clone(&local.limiter),
	}
}
