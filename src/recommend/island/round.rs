use serde::Serialize;

use super::found::Found;

#[derive(Serialize)]
pub(super) struct Glance {
	pub candidate: usize,
	pub name: String,
	pub seed: usize,
	pub user: usize,
}

#[derive(Serialize)]
pub(super) struct Round {
	pub island: Vec<Glance>,
	pub next_without: Option<usize>,
}

impl Round {
	pub(super) fn of(found: &Found, next_without: Option<usize>) -> Self {
		Self {
			island: found
				.island
				.iter()
				.zip(&found.cohort)
				.zip(&found.candidate)
				.map(|((island, cohort), candidate)| Glance {
					candidate: candidate.len(),
					name: island.name.clone(),
					seed: island.member.len(),
					user: cohort.len(),
				})
				.collect(),
			next_without,
		}
	}
}
