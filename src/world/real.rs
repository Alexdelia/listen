use std::sync::Arc;

use console::Term;
use listen_clock::{Clock, Wall};
use listen_process::System;
use listen_terminal::{Complaint, Screen};

use super::World;
use crate::endpoint::Endpoint;

pub(crate) fn real() -> World {
	let clock: Arc<dyn Clock> = Arc::new(Wall);
	let agent = listen_agent::agent_on(Arc::clone(&clock));
	let download = listen_agent::download_agent_on(Arc::clone(&clock));
	let status_kept = listen_agent::status_kept_agent_on(Arc::clone(&clock));

	World {
		agent,
		bar: Term::buffered_stderr(),
		clock,
		download,
		endpoint: Endpoint::real(),
		err: Box::new(Complaint),
		out: Box::new(Screen),
		run: Arc::new(System),
		status_kept,
		term: Term::stderr(),
	}
}
