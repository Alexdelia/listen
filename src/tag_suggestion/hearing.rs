use std::{collections::HashSet, path::PathBuf, sync::Arc};

use console::Term;
use listen_clock::Clock;
use listen_process::{Halt, Run};
use ureq::Agent;

use crate::{declaration::Source, endpoint::Endpoint, env::Var};

use super::screen::Screen;

pub(super) struct Hearing {
	pub agent: Agent,
	pub cache_root: PathBuf,
	pub carried: HashSet<String>,
	pub clock: Arc<dyn Clock>,
	pub endpoint: Endpoint,
	pub env: fn(Var) -> miette::Result<String>,
	pub halt: Halt,
	pub run: Arc<dyn Run>,
	pub screen: Arc<Screen>,
	pub source: Source,
	pub term: Term,
	pub url: String,
}
