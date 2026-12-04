use std::sync::Arc;

use console::Term;
use listen_clock::Wall;
use listen_process::System;
use listen_terminal::{Complaint, Screen};

use super::World;
use crate::endpoint::Endpoint;

pub(crate) fn real() -> World {
	World {
		clock: Arc::new(Wall),
		endpoint: Endpoint::real(),
		err: Box::new(Complaint),
		out: Box::new(Screen),
		run: Box::new(System),
		term: Term::stderr(),
	}
}
