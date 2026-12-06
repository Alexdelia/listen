use std::path::Path;

use serde::Serialize;

use crate::declaration::Quality;

use super::{
	super::labelled::Labelled, cohort, cohort_summary::Cohort, partition, rank, score::Candidate,
	seed,
};

#[derive(Serialize)]
pub(super) struct Island {
	pub candidate: usize,
	pub cohort: Cohort,
	pub name: String,
	pub promise: f32,
	#[serde(rename = "q")]
	pub quality: f32,
	pub seed: Vec<Seed>,
}

#[derive(Serialize)]
pub(super) struct Seed {
	pub listener: usize,
	#[serde(rename = "q")]
	pub quality: Quality,
	#[serde(flatten)]
	pub recording: Labelled,
}

impl Seed {
	fn labelled(self, recording: &Path) -> Self {
		Self {
			recording: self.recording.read(recording),
			..self
		}
	}
}

impl Island {
	pub(super) fn labelled(self, recording: &Path) -> Self {
		Self {
			seed: self
				.seed
				.into_iter()
				.map(|seed| seed.labelled(recording))
				.collect(),
			..self
		}
	}

	pub(super) fn of(
		island: &partition::Island,
		member: &[cohort::Member],
		candidate: &[Candidate],
		library: &seed::Library,
	) -> Self {
		Self {
			candidate: candidate.len(),
			cohort: Cohort::of(member),
			name: island.name.clone(),
			promise: rank::promise(island, member.len(), library),
			quality: island.quality(&library.seed),
			seed: island
				.member
				.iter()
				.filter_map(|index| library.seed.get(*index))
				.map(|one| Seed {
					listener: one.listener.len(),
					quality: one.quality,
					recording: Labelled::new(one.mbid, None),
				})
				.collect(),
		}
	}
}
