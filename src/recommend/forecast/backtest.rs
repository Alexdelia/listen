use console::style;

use crate::declaration::Q;

use super::calibrate::{Calibration, actual, real};

pub(super) const BAND: usize = 5;

pub(super) struct Band {
	pub(super) count: usize,
	pub(super) raw: f32,
	actual: f32,
	pub(super) q0: f32,
	pub(super) liked: f32,
}

pub(super) fn print(point: &[(Q, f32)], calibration: Calibration) {
	println!(
		"{} {}  {} {:.2}  {calibration}",
		style(&point.len()).bold(),
		style("rated picks").dim(),
		style("spearman").dim(),
		style(&spearman(point)).yellow()
	);
	println!(
		"{}",
		style("band    n  raw  expected  actual   q0  q2+").dim()
	);

	for (number, band) in band(point).iter().enumerate() {
		println!(
			"{number:>4}  {count:>3}  {raw:>3.0}  {expected:>8.0}  {actual:>6.0}  {q0:>3.0}% {liked:>3.0}%",
			number = number + 1,
			count = band.count,
			raw = band.raw,
			expected = calibration.expected(band.raw),
			actual = band.actual,
			q0 = band.q0 * 100.0,
			liked = band.liked * 100.0,
		);
	}
}

pub(super) fn spearman(point: &[(Q, f32)]) -> f32 {
	if point.len() < 2 {
		return 0.0;
	}

	let q: Vec<f32> = point.iter().map(|(q, _)| f32::from(*q)).collect();
	let raw: Vec<f32> = point.iter().map(|(_, raw)| *raw).collect();

	pearson(&rank(&q), &rank(&raw))
}

fn rank(value: &[f32]) -> Vec<f32> {
	let mut order: Vec<usize> = (0..value.len()).collect();
	order.sort_by(|a, b| value[*a].total_cmp(&value[*b]));

	let mut rank = vec![0.0; value.len()];
	let mut start = 0;

	while start < order.len() {
		let mut end = start;
		while end + 1 < order.len()
			&& value[order[end + 1]]
				.total_cmp(&value[order[start]])
				.is_eq()
		{
			end += 1;
		}

		let shared = real(start + end) / 2.0 + 1.0;
		for position in start..=end {
			rank[order[position]] = shared;
		}

		start = end + 1;
	}

	rank
}

fn pearson(x: &[f32], y: &[f32]) -> f32 {
	let count = real(x.len());
	let mean_x = x.iter().sum::<f32>() / count;
	let mean_y = y.iter().sum::<f32>() / count;

	let (covariance, variance_x, variance_y) = x.iter().zip(y).fold(
		(0.0f32, 0.0f32, 0.0f32),
		|(covariance, variance_x, variance_y), (x, y)| {
			let (dx, dy) = (x - mean_x, y - mean_y);
			(
				dx.mul_add(dy, covariance),
				dx.mul_add(dx, variance_x),
				dy.mul_add(dy, variance_y),
			)
		},
	);

	let norm = (variance_x * variance_y).sqrt();
	if norm <= f32::EPSILON {
		return 0.0;
	}

	covariance / norm
}

pub(super) fn band(point: &[(Q, f32)]) -> Vec<Band> {
	let mut sorted = point.to_vec();
	sorted.sort_by(|a, b| a.1.total_cmp(&b.1));

	let size = sorted.len().div_ceil(BAND).max(1);

	sorted
		.chunks(size)
		.map(|chunk| {
			let count = real(chunk.len());
			Band {
				count: chunk.len(),
				raw: chunk.iter().map(|(_, raw)| raw).sum::<f32>() / count,
				actual: chunk.iter().map(|(q, _)| actual(*q)).sum::<f32>() / count,
				q0: real(chunk.iter().filter(|(q, _)| *q == 0).count()) / count,
				liked: real(chunk.iter().filter(|(q, _)| *q >= 2).count()) / count,
			}
		})
		.collect()
}
