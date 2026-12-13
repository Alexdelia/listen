use std::{sync::Arc, time::SystemTime};

use listen_clock::{Clock, test_support::Manual};
use listen_process::test_support::Script;

use super::{heard::Heard, mute::mute, sink::Sink};
use crate::{endpoint::Endpoint, world::World};

const NOTHING_ANSWERS: &str = "http://127.0.0.1:1";

pub(crate) fn in_memory() -> (World, Heard) {
	let heard = Heard {
		err: Sink::default(),
		out: Sink::default(),
	};

	let clock: Arc<dyn Clock> = Arc::new(Manual::at(SystemTime::UNIX_EPOCH));
	let agent = listen_agent::agent_on(Arc::clone(&clock));
	let download = listen_agent::download_agent_on(Arc::clone(&clock));
	let status_kept = listen_agent::status_kept_agent_on(Arc::clone(&clock));

	(
		World {
			agent,
			bar: mute(),
			clock,
			download,
			endpoint: Endpoint::pointed_at(NOTHING_ANSWERS),
			err: Box::new(heard.err.clone()),
			out: Box::new(heard.out.clone()),
			run: Arc::new(Script::new(Vec::new())),
			status_kept,
			term: mute(),
		},
		heard,
	)
}
