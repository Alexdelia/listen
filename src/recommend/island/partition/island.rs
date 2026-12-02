use super::super::seed::{Seed, mean_q};

pub(in crate::recommend::island) struct Island {
	pub name: String,
	pub member: Vec<usize>,
}

impl Island {
	pub(in crate::recommend::island) fn q(&self, seed: &[Seed]) -> f32 {
		mean_q(self.member.iter().filter_map(|member| seed.get(*member)))
	}
}
