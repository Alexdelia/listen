use std::collections::BTreeMap;

use crate::{
	declaration::{Entry, Quality},
	outlier::{age::Age, fetch::ListenCount, gap::Covered, meta::Meta},
};

use super::{
	assign::assign,
	outlying::{Observation, Record, outlying},
	rate::{median_per_q, rate},
	undeclared::{Undeclared, undeclared},
};

pub(super) const MIN_DAY: u64 = 21;

pub(in crate::outlier) struct Analysis {
	pub declared: usize,
	pub declared_per_q: BTreeMap<Quality, usize>,
	pub matched: usize,
	pub median: BTreeMap<Quality, f64>,
	pub outlier: Vec<Record>,
	pub undeclared: Vec<Undeclared>,
}

pub(in crate::outlier) fn analyze(
	list: &[Entry],
	listen: &ListenCount,
	age: &Age,
	meta: &Meta,
	covered: &Covered,
) -> Analysis {
	let assignment = assign(list, listen, meta);
	let observation = observed(list, &assignment.per_entry, age, covered);
	let considered = observation
		.iter()
		.filter(|each| each.days >= MIN_DAY)
		.collect::<Vec<_>>();
	let median = median_per_q(
		considered
			.iter()
			.map(|each| (each.entry.quality, each.rate)),
	);

	Analysis {
		declared: list.len(),
		declared_per_q: declared_per_q(list),
		matched: observation.iter().filter(|each| each.count > 0).count(),
		outlier: outlying(&considered, &median),
		median,
		undeclared: undeclared(listen, &assignment.consumed),
	}
}

fn observed<'entry>(
	list: &'entry [Entry],
	per_entry: &[u32],
	age: &Age,
	covered: &Covered,
) -> Vec<Observation<'entry>> {
	list.iter()
		.zip(per_entry)
		.map(|(entry, count)| {
			let days = covered.days(age.get(&entry.source).copied().unwrap_or(0));

			Observation {
				count: *count,
				days,
				entry,
				rate: rate(*count, days),
			}
		})
		.collect()
}

fn declared_per_q(list: &[Entry]) -> BTreeMap<Quality, usize> {
	let mut per_q = BTreeMap::new();

	for entry in list {
		let count = per_q.entry(entry.quality).or_insert(0_usize);
		*count = count.saturating_add(1);
	}

	per_q
}
