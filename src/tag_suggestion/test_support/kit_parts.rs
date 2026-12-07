use std::{io::Write, sync::Arc, time::SystemTime};

use console::Term;
use listen_clock::test_support::Manual;
use listen_process::Run;
use ureq::Agent;

use crate::{endpoint::Endpoint, tag_suggestion::model::Kit, world::test_support::mute};

pub(in crate::tag_suggestion) struct KitParts {
	pub agent: Agent,
	pub bar: Term,
	pub endpoint: Endpoint,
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
			bar: &self.bar,
			endpoint: &self.endpoint,
			out,
			run,
			term,
		}
	}

	pub(in crate::tag_suggestion) fn pointed_at(origin: &str) -> Self {
		Self {
			agent: listen_agent::agent_on(Arc::new(Manual::at(SystemTime::UNIX_EPOCH))),
			bar: mute(),
			endpoint: Endpoint::pointed_at(origin),
		}
	}
}
