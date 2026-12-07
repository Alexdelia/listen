use std::ops::Range;

use crate::recommend::local::Local;

use super::index::{LIBRARY, index, local};

const SEED_PER_CROWD: u32 = 10;
const USER_PER_CROWD: u32 = 5;
const FIRST_SEED: u32 = 10;
const FIRST_CANDIDATE: u32 = 100;
const PLAYS: u32 = 100;
const QUALITY: u8 = 4;

pub(in crate::recommend::island) fn crowded(served: &[bool]) -> Local {
	let mut listen = Vec::new();
	let mut declared = Vec::new();
	let mut library = Vec::new();

	for (step, has_candidate) in (0..).zip(served) {
		let seed = span(FIRST_SEED, SEED_PER_CROWD, step);

		for user in span(0, USER_PER_CROWD, step) {
			library.push((user, LIBRARY));
			listen.extend(seed.clone().map(|recording| (user, recording, PLAYS)));

			if *has_candidate {
				listen.push((user, FIRST_CANDIDATE.saturating_add(step), PLAYS));
			}
		}

		declared.extend(seed.map(|recording| (recording, QUALITY)));
	}

	local(&declared, index(&listen, &library))
}

fn span(first: u32, width: u32, step: u32) -> Range<u32> {
	let start = first.saturating_add(step.saturating_mul(width));

	start..start.saturating_add(width)
}
