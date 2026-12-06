use crate::declaration::Quality;

use super::{super::count::real, actual::actual};

pub(super) const BAND: usize = 5;

pub(super) struct Band {
	pub actual: f32,
	pub count: usize,
	pub liked: f32,
	pub q0: f32,
	pub raw: f32,
}

pub(super) fn band(point: &[(Quality, f32)]) -> Vec<Band> {
	let mut sorted = point.to_vec();
	sorted.sort_by(|left, right| left.1.total_cmp(&right.1));

	let size = sorted.len().div_ceil(BAND).max(1);

	sorted.chunks(size).map(summary).collect()
}

fn summary(chunk: &[(Quality, f32)]) -> Band {
	let count = real(chunk.len());

	Band {
		actual: chunk
			.iter()
			.map(|&(quality, _)| actual(quality))
			.sum::<f32>()
			/ count,
		count: chunk.len(),
		liked: real(chunk.iter().filter(|&&(quality, _)| quality >= 2).count()) / count,
		q0: real(chunk.iter().filter(|&&(quality, _)| quality == 0).count()) / count,
		raw: chunk.iter().map(|&(_, raw)| raw).sum::<f32>() / count,
	}
}
