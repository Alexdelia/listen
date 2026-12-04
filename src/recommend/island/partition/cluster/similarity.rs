use super::{
	super::super::seed::Seed,
	audience::{Audience, WORD_BIT},
};

pub(in crate::recommend::island::partition) struct Similarity {
	value: Vec<Vec<f64>>,
}

impl Similarity {
	pub(super) fn edge(&self, threshold: f64) -> Vec<(usize, usize, f64)> {
		self.value
			.iter()
			.enumerate()
			.flat_map(|(from, row)| {
				row.iter()
					.enumerate()
					.skip(from.saturating_add(1))
					.filter(|&(_, weight)| *weight >= threshold)
					.map(move |(to, weight)| (from, to, *weight))
			})
			.collect()
	}

	pub(super) fn of(&self, from: usize, to: usize) -> f64 {
		self.value
			.get(from)
			.and_then(|row| row.get(to))
			.copied()
			.unwrap_or_default()
	}

	pub(in crate::recommend::island::partition) fn restrict(&self, keep: &[usize]) -> Self {
		Self {
			value: keep
				.iter()
				.map(|from| keep.iter().map(|to| self.of(*from, *to)).collect())
				.collect(),
		}
	}

	pub(super) const fn seed(&self) -> usize {
		self.value.len()
	}
}

pub(in crate::recommend::island::partition) fn similarity(
	seed: &[Seed],
	user: usize,
) -> Similarity {
	let word = user.div_ceil(WORD_BIT).max(1);
	let audience: Vec<Audience> = seed.iter().map(|one| Audience::of(one, word)).collect();
	let mut value = vec![vec![0.0_f64; audience.len()]; audience.len()];

	for (from, left) in audience.iter().enumerate() {
		for (to, right) in audience.iter().enumerate().skip(from.saturating_add(1)) {
			let cosine = left.cosine(right);

			put(&mut value, from, to, cosine);
			put(&mut value, to, from, cosine);
		}
	}

	Similarity { value }
}

fn put(value: &mut [Vec<f64>], from: usize, to: usize, weight: f64) {
	value
		.get_mut(from)
		.and_then(|row| row.get_mut(to))
		.into_iter()
		.for_each(|cell| *cell = weight);
}
