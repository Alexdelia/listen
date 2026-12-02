use crate::args::IslandArg;

use super::{
	super::{
		attraction,
		feed::{self, Fed},
		local::Local,
		log::Log,
	},
	converge,
	narrow::{narrowed, narrows},
	partition::{self, Request},
	report, score, seed, select,
};

pub(in crate::recommend) fn feed(local: &Local, arg: &IslandArg, log: Log) -> miette::Result<Fed> {
	let index = &local.index;
	attraction::declare(&index.db)?;
	let library = seed::load(&local.entry, index)?;

	let request = request(arg);
	let tuning = score::Tuning {
		damp: arg.popularity_damp,
		allow_known_artist: arg.allow_known_artist,
		backing: if request.asked() {
			score::Backing::Reach
		} else {
			score::Backing::Head
		},
	};
	let converge::Converged { found, round } = if narrows(arg, &request) {
		converge::narrowed(converge::raise(
			index,
			&library,
			narrowed(&library, arg, &request)?,
			tuning,
		)?)
	} else {
		converge::of(
			index,
			&library,
			&partition::terrain(&library),
			arg.granularity,
			tuning,
		)?
	};

	let report = report::of(
		&report::Run {
			meta: &index.meta,
			library: &library,
			tuning,
			granularity: arg.granularity,
			mode: mode(arg, &request),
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
					name: island.name,
					member: island.member.len(),
				})
				.collect(),
			found.candidate,
			arg.ask,
			tuning,
			arg.granularity,
			log,
		)),
		report: feed::Report::Island(report),
	})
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

fn request(arg: &IslandArg) -> partition::Request {
	partition::Request {
		recording: arg.seed.clone(),
		genre: arg.genre.clone(),
	}
}
