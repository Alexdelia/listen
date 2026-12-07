use std::collections::HashSet;

use super::{
	cohort::{self, Member},
	found::Found,
	index::Index,
	partition::{self, Island, Terrain},
	rank,
	round::Round,
	score::{self, Tuning},
	seed::Library,
};

const ROUND: usize = 3;

pub(super) struct Converged {
	pub found: Found,
	pub round: Vec<Round>,
}

pub(super) fn narrowed(found: Found) -> Converged {
	let round = vec![Round::of(&found, None)];

	Converged {
		found: found.live(),
		round,
	}
}

pub(super) fn raise(
	index: &Index,
	library: &Library,
	island: Vec<Island>,
	tuning: Tuning,
) -> miette::Result<Found> {
	let unranked: Vec<Vec<Member>> = island
		.iter()
		.map(|one| cohort::of(library, one, cohort::SIZE))
		.collect();

	let (ranked, cohort) = rank::by_promise(island, unranked, library);
	let candidate = score::of(index, &cohort, tuning)?;

	Ok(Found {
		candidate,
		cohort,
		island: ranked,
	})
}

pub(super) const fn settled(round: usize, seed: usize, without: usize, library: usize) -> bool {
	round.saturating_add(1) == ROUND || seed == 0 || without.saturating_add(seed) >= library
}

pub(super) fn of(
	index: &Index,
	library: &Library,
	terrain: &Terrain,
	granularity: f64,
	tuning: Tuning,
) -> miette::Result<Converged> {
	let mut without: HashSet<usize> = HashSet::new();
	let mut round = Vec::new();

	loop {
		let island = partition::of(terrain, granularity, &without);
		let found = raise(index, library, island, tuning)?;
		let barren = found.barren();

		if barren.is_empty() {
			round.push(Round::of(&found, None));
			return Ok(Converged { found, round });
		}

		let seed = found.seed(&barren);

		if settled(round.len(), seed.len(), without.len(), library.seed.len()) {
			round.push(Round::of(&found, None));
			return Ok(Converged {
				found: found.live(),
				round,
			});
		}

		without.extend(seed);
		round.push(Round::of(&found, Some(without.len())));
	}
}
