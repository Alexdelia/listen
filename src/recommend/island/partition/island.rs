use super::super::seed::{Seed, mean_q};

pub(in crate::recommend::island) struct Island {
	pub member: Vec<usize>,
	pub name: String,
}

impl Island {
	pub(in crate::recommend::island) fn quality(&self, seed: &[Seed]) -> f32 {
		mean_q(self.member.iter().filter_map(|member| seed.get(*member)))
	}
}
