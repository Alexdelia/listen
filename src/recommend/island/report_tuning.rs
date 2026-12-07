use serde::Serialize;

use super::{cohort, score};

#[derive(Serialize)]
pub(super) struct Tuning {
	allow_known_artist: bool,
	backing: score::Backing,
	cohort_size: usize,
	granularity: f64,
	min_backer: u32,
	min_distinct_backer: u32,
	per_island: usize,
	popularity_damp: f32,
}

impl Tuning {
	pub(super) const fn of(tuning: score::Tuning, granularity: f64) -> Self {
		Self {
			allow_known_artist: tuning.allow_known_artist,
			backing: tuning.backing,
			cohort_size: cohort::SIZE,
			granularity,
			min_backer: score::MIN_BACKER,
			min_distinct_backer: score::MIN_DISTINCT_BACKER,
			per_island: score::PER_ISLAND,
			popularity_damp: tuning.damp,
		}
	}
}
