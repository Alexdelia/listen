use serde::Serialize;

use super::seed;

#[derive(Serialize)]
pub(super) struct Library {
	#[serde(rename = "q")]
	pub quality: f32,
	pub seed: usize,
	pub unsupported: usize,
	pub user: usize,
}

impl Library {
	pub(super) fn of(library: &seed::Library) -> Self {
		Self {
			quality: library.quality(),
			seed: library.seed.len(),
			unsupported: library.unsupported(),
			user: library.user.len(),
		}
	}
}
