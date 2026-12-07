use crate::{
	declaration::Source,
	recommend::island::{found::Found, score::Candidate},
};

use super::{cohort, island};

pub(in crate::recommend::island) fn candidate(count: usize) -> Vec<Candidate> {
	(0..count)
		.map(|step| Candidate {
			backer: 5,
			listener: 10,
			mbid: Source::from_bytes([u8::try_from(step).unwrap_or_default(); 16]),
			plays: 40,
			score: 1.0,
		})
		.collect()
}

pub(in crate::recommend::island) fn found(served: &[usize]) -> Found {
	Found {
		candidate: served.iter().map(|count| candidate(*count)).collect(),
		cohort: served
			.iter()
			.map(|count| cohort(count.saturating_add(1)))
			.collect(),
		island: served
			.iter()
			.enumerate()
			.map(|(step, count)| {
				island(&format!("isl{step}"), &[step, step.saturating_add(*count)])
			})
			.collect(),
	}
}
