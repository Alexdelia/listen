use super::{
	cohort::{self, Member},
	partition::Island,
	real,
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
		.map(|(island, cohort)| (promise(&island, cohort.len(), library), island, cohort))
		.collect();

	ranked.sort_by(|a, b| b.0.total_cmp(&a.0));

	ranked
		.into_iter()
		.map(|(_, island, cohort)| (island, cohort))
		.unzip()
}

pub(super) fn promise(island: &Island, cohort: usize, library: &Library) -> f32 {
	let support = real::of(cohort);
	let full_cohort = real::of(cohort::SIZE);

	library
		.q()
		.mul_add(full_cohort, island.q(&library.seed) * support)
		/ (support + full_cohort)
}
