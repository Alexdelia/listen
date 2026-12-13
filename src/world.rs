mod real;
#[cfg(test)]
mod real_test;
#[cfg(test)]
pub(crate) mod test_support;

use std::{io::Write, sync::Arc};

use console::Term;
use listen_clock::Clock;
use listen_process::Run;
use ureq::Agent;

use crate::endpoint::Endpoint;

pub(crate) use real::real;

pub(crate) struct World {
	pub agent: Agent,
	pub bar: Term,
	pub clock: Arc<dyn Clock>,
	pub download: Agent,
	pub endpoint: Endpoint,
	pub err: Box<dyn Write + Send>,
	pub out: Box<dyn Write + Send>,
	pub run: Arc<dyn Run>,
	pub status_kept: Agent,
	pub term: Term,
}
