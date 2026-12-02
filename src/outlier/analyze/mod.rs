mod assign;
mod rate;
mod undeclared;

use std::collections::BTreeMap;

use crate::declaration::{Entry, Q, Source};

use super::{age::Age, fetch::ListenCount, gap::Covered, meta::Meta};

pub(super) use undeclared::Undeclared;

use assign::assign;
use rate::{median_per_q, nearest_q, rate};
use undeclared::undeclared;

pub(super) const MIN_DAY: u64 = 21;

pub(super) struct Analysis {
	pub median: BTreeMap<Q, f64>,
	pub declared_per_q: BTreeMap<Q, usize>,
	pub outlier: Vec<Record>,
	pub undeclared: Vec<Undeclared>,
	pub matched: usize,
	pub declared: usize,
}

pub(super) struct Record {
	pub mbid: Source,
	pub declared: Q,
	pub observed: Q,
	pub listen: u32,
	pub days: u64,
	pub rate: f64,
}

pub(super) fn analyze(
	list: &[Entry],
	listen: &ListenCount,
	age: &Age,
	meta: &Meta,
	covered: &Covered,
) -> Analysis {
	let count = assign(list, listen, meta);
	let consumed = count.consumed;

	let observation = list
		.iter()
		.zip(count.per_entry)
		.map(|(entry, count)| {
			let days = covered.days(age.get(&entry.s).copied().unwrap_or(0));

			(entry, count, days, rate(count, days))
		})
		.collect::<Vec<_>>();

	let matched = observation
		.iter()
		.filter(|(_, count, ..)| *count > 0)
		.count();

	let considered = observation
		.iter()
		.copied()
		.filter(|(_, _, days, _)| *days >= MIN_DAY)
		.collect::<Vec<_>>();

	let median = median_per_q(
		considered
			.iter()
			.map(|(entry, _, _, rate)| (entry.q, *rate)),
	);

	let mut outlier = considered
		.into_iter()
		.filter_map(|(entry, listen, days, rate)| {
			let observed = nearest_q(&median, rate)?;

			(observed != entry.q).then_some(Record {
				mbid: entry.s,
				declared: entry.q,
				observed,
				listen,
				days,
				rate,
			})
		})
		.collect::<Vec<_>>();

	outlier.sort_by(|a, b| {
		b.declared
			.abs_diff(b.observed)
			.cmp(&a.declared.abs_diff(a.observed))
			.then(b.rate.total_cmp(&a.rate))
	});

	let undeclared = undeclared(listen, &consumed);

	Analysis {
		median,
		declared_per_q: declared_per_q(list),
		outlier,
		undeclared,
		matched,
		declared: list.len(),
	}
}

fn declared_per_q(list: &[Entry]) -> BTreeMap<Q, usize> {
	let mut per_q = BTreeMap::new();

	for entry in list {
		*per_q.entry(entry.q).or_insert(0) += 1;
	}

	per_q
}
