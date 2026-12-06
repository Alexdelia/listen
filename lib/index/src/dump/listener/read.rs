use listen_clock::Clock;
use miette::miette;
use ureq::Agent;

use super::{
	super::super::{
		board::{Board, Planned},
		progress::Measure,
	},
	archive::listed,
	published::Published,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
	Name,
}

impl Planned for Stage {
	type Cost = u64;

	fn measure(self, cost: &u64) -> Measure {
		Measure::Byte(*cost)
	}

	fn title(self) -> &'static str {
		"name"
	}
}

pub(super) fn read(
	clock: &dyn Clock,
	agent: &Agent,
	published: &Published,
	username: &str,
) -> miette::Result<Option<u32>> {
	Board::of(clock, &[Stage::Name], &published.size).map_or_else(Err, |board| {
		board.run(Stage::Name, |bar| {
			let body = agent
				.get(&published.url)
				.call()
				.map_err(|reason| unreachable_dump(&published.url, &reason.to_string()))?
				.into_body()
				.into_reader();

			listed(&mut bar.wrap_read(body), username)
		})
	})
}

fn unreachable_dump(url: &str, reason: &str) -> miette::Report {
	miette!(
		help = "the listens dump is what names a listener, the run goes on without it",
		"failed to fetch {url}\n{reason}"
	)
}
