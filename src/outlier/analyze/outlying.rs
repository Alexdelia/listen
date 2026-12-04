use std::collections::BTreeMap;

use crate::declaration::{Entry, Q, Source};

use super::rate::nearest_q;

pub(in crate::outlier) struct Record {
	pub days: u64,
	pub declared: Q,
	pub listen: u32,
	pub mbid: Source,
	pub observed: Q,
	pub rate: f64,
}

pub(super) struct Observation<'entry> {
	pub count: u32,
	pub days: u64,
	pub entry: &'entry Entry,
	pub rate: f64,
}

pub(super) fn outlying(considered: &[&Observation<'_>], median: &BTreeMap<Q, f64>) -> Vec<Record> {
	let mut outlier = considered
		.iter()
		.filter_map(|each| {
			nearest_q(median, each.rate)
				.filter(|observed| *observed != each.entry.q)
				.map(|observed| Record {
					days: each.days,
					declared: each.entry.q,
					listen: each.count,
					mbid: each.entry.s,
					observed,
					rate: each.rate,
				})
		})
		.collect::<Vec<_>>();

	outlier.sort_by(|first, second| {
		second
			.declared
			.abs_diff(second.observed)
			.cmp(&first.declared.abs_diff(first.observed))
			.then(second.rate.total_cmp(&first.rate))
	});

	outlier
}
