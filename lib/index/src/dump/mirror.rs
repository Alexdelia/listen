use listen_clock::Clock;
use listen_process::Run;
use ureq::Agent;

use crate::Source;

#[derive(Clone, Copy)]
pub(crate) struct Mirror<'mirror> {
	pub agent: &'mirror Agent,
	pub base: &'mirror str,
	pub clock: &'mirror dyn Clock,
	pub run: &'mirror dyn Run,
}

impl<'mirror> Mirror<'mirror> {
	pub(crate) fn of(source: &'mirror Source<'_>) -> Self {
		Self {
			agent: source.download,
			base: source.over,
			clock: source.clock,
			run: source.run,
		}
	}
}
