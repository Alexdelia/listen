use crate::recommend::count::wide;

use super::super::super::seed::Seed;

pub(super) const WORD_BIT: usize = 64;

pub(super) struct Audience {
	bit: Vec<u64>,
	size: usize,
}

impl Audience {
	pub(super) fn cosine(&self, other: &Self) -> f64 {
		let shared: u32 = self
			.bit
			.iter()
			.zip(&other.bit)
			.map(|(own, peer)| (own & peer).count_ones())
			.sum();

		if shared == 0 {
			return 0.0;
		}

		f64::from(shared) / (wide(self.size) * wide(other.size)).sqrt()
	}

	pub(super) fn of(seed: &Seed, word: usize) -> Self {
		let mut bit = vec![0_u64; word];

		for listener in &seed.listener {
			let user = usize::try_from(listener.user).unwrap_or(usize::MAX);

			bit.get_mut(user.div_euclid(WORD_BIT))
				.into_iter()
				.for_each(|slot| *slot |= mask(user));
		}

		Self {
			bit,
			size: seed.listener.len(),
		}
	}
}

fn mask(user: usize) -> u64 {
	let offset = u32::try_from(user.rem_euclid(WORD_BIT)).unwrap_or_default();

	1_u64.wrapping_shl(offset)
}
