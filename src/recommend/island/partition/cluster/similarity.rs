use crate::recommend::count::wide;

use super::super::super::seed::Seed;

pub(in crate::recommend::island::partition) struct Similarity {
	value: Vec<f64>,
	seed: usize,
}

impl Similarity {
	pub(super) fn of(&self, a: usize, b: usize) -> f64 {
		self.value[a * self.seed + b]
	}

	pub(super) const fn seed(&self) -> usize {
		self.seed
	}

	pub(in crate::recommend::island::partition) fn restrict(&self, keep: &[usize]) -> Self {
		let seed = keep.len();
		let mut value = vec![0.0; seed * seed];

		for (a, from_a) in keep.iter().enumerate() {
			for (b, from_b) in keep.iter().enumerate() {
				value[a * seed + b] = self.of(*from_a, *from_b);
			}
		}

		Self { value, seed }
	}

	pub(super) fn edge(&self, threshold: f64) -> Vec<(usize, usize, f64)> {
		let mut edge = Vec::new();

		for a in 0..self.seed {
			for b in (a + 1)..self.seed {
				let weight = self.of(a, b);
				if weight >= threshold {
					edge.push((a, b, weight));
				}
			}
		}

		edge
	}
}

pub(in crate::recommend::island::partition) fn similarity(
	seed: &[Seed],
	user: usize,
) -> Similarity {
	let word = user.div_ceil(u64::BITS as usize).max(1);
	let mut bit = vec![0u64; seed.len() * word];

	for (index, seed) in seed.iter().enumerate() {
		for listener in &seed.listener {
			let listener = listener.user as usize;
			bit[index * word + listener / 64] |= 1 << (listener % 64);
		}
	}

	let mut value = vec![0.0; seed.len() * seed.len()];

	for a in 0..seed.len() {
		let size_a = seed[a].listener.len();
		if size_a == 0 {
			continue;
		}

		for b in (a + 1)..seed.len() {
			let size_b = seed[b].listener.len();
			if size_b == 0 {
				continue;
			}

			let shared: u32 = (0..word)
				.map(|w| (bit[a * word + w] & bit[b * word + w]).count_ones())
				.sum();
			if shared == 0 {
				continue;
			}

			let cosine = f64::from(shared) / (wide(size_a) * wide(size_b)).sqrt();

			value[a * seed.len() + b] = cosine;
			value[b * seed.len() + a] = cosine;
		}
	}

	Similarity {
		value,
		seed: seed.len(),
	}
}
