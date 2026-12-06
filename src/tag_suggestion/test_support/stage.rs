use std::{sync::Arc, time::SystemTime};

use console::Term;
use listen_agent::test_support::{Answer, Server};
use listen_clock::test_support::Manual;
use listen_process::Run;

use crate::{
	endpoint::Endpoint,
	meta_brainz::test_support::permissive,
	tag_suggestion::suggester::{CacheRoot, Suggester},
	test_support::Scratch,
	world::test_support::mute,
};

use super::booth::absent;

pub(in crate::tag_suggestion) struct Stage {
	pub cache: Box<CacheRoot>,
	pub scratch: Scratch,
	pub server: Server,
}

impl Stage {
	pub(in crate::tag_suggestion) fn new(name: &str, answer_list: Vec<Answer>) -> Self {
		let scratch = Scratch::new(name);
		let root = scratch.path().to_path_buf();

		Self {
			cache: Box::new(move || Ok(root.clone())),
			scratch,
			server: Server::in_turn(answer_list).expect("a loopback port"),
		}
	}

	pub(in crate::tag_suggestion) fn suggester(
		&self,
		run: Arc<dyn Run>,
		term: Term,
	) -> Suggester<'_> {
		Suggester {
			bar: mute(),
			cache: self.cache.as_ref(),
			clock: Arc::new(Manual::at(SystemTime::UNIX_EPOCH)),
			credential: absent(),
			enabled: true,
			endpoint: Endpoint::pointed_at(self.server.origin()),
			env: |_var| Ok(String::from("id")),
			limiter: permissive(),
			run,
			term,
		}
	}
}
