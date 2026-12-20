use std::{io::Write, sync::Arc, time::SystemTime};

use console::Term;
use listen_clock::test_support::Manual;
use listen_process::{Halt, Run};
use ureq::Agent;

use crate::{
	endpoint::Endpoint,
	tag_suggestion::{model::Kit, screen::Screen},
	world::test_support::mute,
};

pub(in crate::tag_suggestion) struct KitParts {
	pub agent: Agent,
	pub endpoint: Endpoint,
	pub halt: Halt,
	pub screen: Screen,
}

impl KitParts {
	pub(in crate::tag_suggestion) fn kit<'kit>(
		&'kit self,
		out: &'kit mut dyn Write,
		run: &'kit dyn Run,
		term: &'kit Term,
	) -> Kit<'kit> {
		Kit {
			agent: &self.agent,
			endpoint: &self.endpoint,
			halt: &self.halt,
			out,
			run,
			screen: &self.screen,
			term,
		}
	}

	pub(in crate::tag_suggestion) fn pointed_at(origin: &str) -> Self {
		Self {
			agent: listen_agent::agent_on(Arc::new(Manual::at(SystemTime::UNIX_EPOCH))),
			endpoint: Endpoint::pointed_at(origin),
			halt: Halt::default(),
			screen: Screen::attached(&mute()),
		}
	}
}
