use crate::declaration::Quality;

use super::super::count::real;

pub(super) fn spearman(point: &[(Quality, f32)]) -> f32 {
	if point.len() < 2 {
		return 0.0;
	}

	let quality_list: Vec<f32> = point
		.iter()
		.map(|&(quality, _)| f32::from(quality))
		.collect();
	let raw: Vec<f32> = point.iter().map(|&(_, raw)| raw).collect();

	pearson(&rank(&quality_list), &rank(&raw))
}

fn pearson(left: &[f32], right: &[f32]) -> f32 {
	let count = real(left.len());
	let mean_left = left.iter().sum::<f32>() / count;
	let mean_right = right.iter().sum::<f32>() / count;

	let (covariance, variance_left, variance_right) = left.iter().zip(right).fold(
		(0.0_f32, 0.0_f32, 0.0_f32),
		|(covariance, variance_left, variance_right), (&one, &other)| {
			let (delta_left, delta_right) = (one - mean_left, other - mean_right);
			(
				delta_left.mul_add(delta_right, covariance),
				delta_left.mul_add(delta_left, variance_left),
				delta_right.mul_add(delta_right, variance_right),
			)
		},
	);

	let norm = (variance_left * variance_right).sqrt();
	if norm <= f32::EPSILON {
		return 0.0;
	}

	covariance / norm
}

fn rank(value: &[f32]) -> Vec<f32> {
	let mut order: Vec<(usize, f32)> = value.iter().copied().enumerate().collect();
	order.sort_by(|left, right| left.1.total_cmp(&right.1));

	let mut start = 0_usize;
	let mut ranked: Vec<(usize, f32)> = Vec::with_capacity(order.len());

	for run in order.chunk_by(|left, right| left.1.total_cmp(&right.1).is_eq()) {
		let next = start.saturating_add(run.len());
		let shared = real(start.saturating_add(next.saturating_sub(1))) / 2.0 + 1.0;
		ranked.extend(run.iter().map(|&(index, _)| (index, shared)));
		start = next;
	}

	ranked.sort_by_key(|&(index, _)| index);

	ranked.into_iter().map(|(_, rank)| rank).collect()
}
