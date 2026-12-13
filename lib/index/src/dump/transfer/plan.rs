use std::ops::Range;

#[derive(Clone, Copy, Debug)]
pub(super) struct Shape {
	pub checkpoint: u64,
	pub chunk: u64,
	pub min_part: u64,
	pub part_max: u64,
}

impl Shape {
	pub(super) const DEFAULT: Self = Self {
		checkpoint: 64 * 1024 * 1024,
		chunk: 8 * 1024 * 1024,
		min_part: 64 * 1024 * 1024,
		part_max: 6,
	};
}

fn count(size: u64, shape: Shape) -> u64 {
	size.div_ceil(shape.min_part).clamp(1, shape.part_max)
}

pub(super) fn split(size: u64, shape: Shape) -> Vec<Range<u64>> {
	if size == 0 {
		return Vec::new();
	}

	let count = count(size, shape);
	let per = size.div_ceil(count);

	(0..count)
		.map(|index| {
			let start = index.saturating_mul(per);

			start..start.saturating_add(per).min(size)
		})
		.collect()
}
