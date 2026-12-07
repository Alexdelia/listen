use std::{path::Path, sync::Arc};

use console::Term;
use listen_clock::Clock;

use crate::args::IslandArg;

use super::{
	super::{
		attraction,
		feed::{self, Fed},
		local::Local,
		log::Log,
	},
	converge::{self, Converged},
	index::Index,
	narrow::{narrowed, narrows},
	partition::{self, Request},
	report, score,
	seed::{self, Library},
	select::{self, Setting},
};

pub(in crate::recommend) fn feed(
	local: &Local,
	arg: &IslandArg,
	log: Log,
	clock: Arc<dyn Clock>,
	term: Term,
	recording: &Path,
) -> miette::Result<Fed> {
	let index = &local.index;
	let library =
		attraction::declare(&index.db).map_or_else(Err, |()| seed::load(&local.entry, index))?;

	let request = request(arg);
	let tuning = tuning(arg, &request);
	let Converged { found, round } = converged(index, &library, arg, &request, tuning, recording)?;

	let report = report::of(
		&report::Run {
			granularity: arg.granularity,
			library: &library,
			meta: &index.meta,
			mode: mode(arg, &request),
			tuning,
		},
		&found,
		round,
	);

	Ok(Fed {
		feed: Box::new(select::stream(
			found
				.island
				.into_iter()
				.map(|island| select::Island {
					member: island.member.len(),
					name: island.name,
				})
				.collect(),
			found.candidate,
			Setting {
				ask: arg.ask,
				granularity: arg.granularity,
				tuning,
			},
			log,
			clock,
			term,
		)),
		report: feed::Report::Island(report),
	})
}

fn converged(
	index: &Index,
	library: &Library,
	arg: &IslandArg,
	request: &Request,
	tuning: score::Tuning,
	recording: &Path,
) -> miette::Result<Converged> {
	if narrows(arg, request) {
		let island = narrowed(library, arg, request, recording)?;

		return Ok(converge::narrowed(converge::raise(
			index, library, island, tuning,
		)?));
	}

	converge::of(
		index,
		library,
		&partition::terrain(library, recording),
		arg.granularity,
		tuning,
	)
}

const fn mode(arg: &IslandArg, request: &Request) -> report::Mode {
	if request.asked() {
		return report::Mode::Requested;
	}

	if arg.island.is_some() {
		return report::Mode::Pinned;
	}

	report::Mode::Detected
}

fn request(arg: &IslandArg) -> Request {
	Request {
		genre: arg.genre.clone(),
		recording: arg.seed.clone(),
	}
}

const fn tuning(arg: &IslandArg, request: &Request) -> score::Tuning {
	score::Tuning {
		allow_known_artist: arg.allow_known_artist,
		backing: if request.asked() {
			score::Backing::Reach
		} else {
			score::Backing::Head
		},
		damp: arg.popularity_damp,
	}
}
