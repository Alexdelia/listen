use std::collections::BTreeMap;

use crate::declaration::Quality;

pub(super) fn rate(listen: u32, days: u64) -> f64 {
	f64::from(listen) / f64::from(u32::try_from(days.max(1)).unwrap_or(u32::MAX))
}

pub(super) fn median_per_q(
	observation: impl Iterator<Item = (Quality, f64)>,
) -> BTreeMap<Quality, f64> {
	let mut per_q: BTreeMap<Quality, Vec<f64>> = BTreeMap::new();

	for (quality, rate) in observation {
		per_q.entry(quality).or_default().push(rate);
	}

	per_q
		.into_iter()
		.map(|(quality, mut rate)| (quality, median(&mut rate)))
		.collect()
}

pub(super) fn nearest_q(median: &BTreeMap<Quality, f64>, rate: f64) -> Option<Quality> {
	median
		.iter()
		.map(|(quality, middle)| (*quality, (rate - middle).abs()))
		.min_by(|first, second| first.1.total_cmp(&second.1))
		.map(|nearest| nearest.0)
}

fn median(rate: &mut [f64]) -> f64 {
	rate.sort_by(f64::total_cmp);

	let last = rate.len().saturating_sub(1);
	let lower = rate.get(last.div_euclid(2)).copied();
	let upper = rate.get(rate.len().div_euclid(2)).copied();

	lower
		.zip(upper)
		.map_or(0.0, |(low, high)| f64::midpoint(low, high))
}
