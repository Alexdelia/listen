use std::collections::HashMap;

#[derive(Default)]
pub(super) struct Profile(HashMap<u32, f32>);

impl Profile {
	pub(super) fn cosine(&self, other: &Self) -> f32 {
		let dot: f32 = self
			.0
			.iter()
			.filter_map(|(seed, strength)| other.0.get(seed).map(|theirs| strength * theirs))
			.sum();
		let norm = self.norm() * other.norm();

		if norm <= f32::EPSILON {
			return 0.0;
		}

		dot / norm
	}

	fn norm(&self) -> f32 {
		self.0
			.values()
			.map(|strength| strength * strength)
			.sum::<f32>()
			.sqrt()
	}

	pub(super) fn of_strength(strength: impl IntoIterator<Item = (u32, f32)>) -> Self {
		Self(strength.into_iter().collect())
	}
}
