use std::{path::Path, sync::Arc};

use listen_agent::{download_agent_on, test_support::Server};
use listen_clock::Clock;
use listen_process::Run;
use ureq::Agent;

use crate::{dump::Mirror, test_support::clock::fixed};

pub(crate) struct Served {
	download: Agent,
	server: Server,
}

impl Served {
	pub(crate) fn base(&self) -> &str {
		self.server.origin()
	}

	fn holding(server: Server) -> Self {
		Self {
			download: download_agent_on(Arc::new(fixed())),
			server,
		}
	}

	pub(crate) fn mirror<'mirror>(
		&'mirror self,
		run: &'mirror dyn Run,
		clock: &'mirror dyn Clock,
	) -> Mirror<'mirror> {
		Mirror {
			base: self.server.origin(),
			clock,
			download: &self.download,
			run,
		}
	}

	pub(crate) fn of_dir(dir: &Path) -> Self {
		Self::holding(Server::ranging(dir).expect("a loopback port"))
	}

	pub(crate) fn refusing() -> Self {
		Self::holding(Server::answering(404, b"").expect("a loopback port"))
	}
}
