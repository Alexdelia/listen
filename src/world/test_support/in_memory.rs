use std::{sync::Arc, time::SystemTime};

use listen_clock::test_support::Manual;
use listen_process::test_support::Script;

use super::{heard::Heard, mute::mute, sink::Sink};
use crate::{endpoint::Endpoint, world::World};

const NOTHING_ANSWERS: &str = "http://127.0.0.1:1";

pub(crate) fn in_memory() -> (World, Heard) {
	let heard = Heard {
		err: Sink::default(),
		out: Sink::default(),
	};

	(
		World {
			bar: mute(),
			clock: Arc::new(Manual::at(SystemTime::UNIX_EPOCH)),
			endpoint: Endpoint::pointed_at(NOTHING_ANSWERS),
			err: Box::new(heard.err.clone()),
			out: Box::new(heard.out.clone()),
			run: Arc::new(Script::new(Vec::new())),
			term: mute(),
		},
		heard,
	)
}
