use crate::recommend::count::real;

use super::{
	cohort::{self, Member},
	partition::Island,
	seed::Library,
};

pub(super) fn by_promise(
	island: Vec<Island>,
	cohort: Vec<Vec<Member>>,
	library: &Library,
) -> (Vec<Island>, Vec<Vec<Member>>) {
	let mut ranked: Vec<(f32, Island, Vec<Member>)> = island
		.into_iter()
		.zip(cohort)
		.map(|(each, members)| (promise(&each, members.len(), library), each, members))
		.collect();

	ranked.sort_by(|left, right| right.0.total_cmp(&left.0));

	ranked
		.into_iter()
		.map(|(_, each, members)| (each, members))
		.unzip()
}

pub(super) fn promise(island: &Island, cohort: usize, library: &Library) -> f32 {
	let support = real(cohort);
	let full_cohort = real(cohort::SIZE);

	library
		.quality()
		.mul_add(full_cohort, island.quality(&library.seed) * support)
		/ (support + full_cohort)
}
