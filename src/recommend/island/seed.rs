use std::collections::HashMap;

use miette::IntoDiagnostic;

use crate::declaration::{Entry, Q, Source, value};

use super::{
	super::{attraction, declared},
	index::Index,
	real,
};

pub(super) struct Listener {
	pub user: u32,
	pub weight: f32,
}

pub(super) struct Seed {
	pub mbid: Source,
	pub q: Q,
	pub listener: Vec<Listener>,
}

impl Seed {
	pub(super) fn weight(&self) -> f32 {
		value::weight(self.q)
	}
}

pub(super) struct Library {
	pub seed: Vec<Seed>,
	pub user: Vec<i64>,
	pub declared: Vec<Source>,
}

impl Library {
	pub(super) const fn unsupported(&self) -> usize {
		self.declared.len() - self.seed.len()
	}

	pub(super) fn q(&self) -> f32 {
		mean_q(self.seed.iter())
	}
}

pub(super) fn mean_q<'s>(seed: impl Iterator<Item = &'s Seed>) -> f32 {
	let (sum, count) = seed.fold((0.0, 0), |(sum, count), seed| {
		(sum + f32::from(seed.q), count + 1)
	});

	if count == 0 {
		return 0.0;
	}

	sum / real::of(count)
}

pub(super) fn load(entry: &[Entry], index: &Index) -> miette::Result<Library> {
	declared::table(&index.db, entry)?;

	let mut listen: HashMap<Source, Vec<Listener>> = HashMap::new();
	let mut dense: HashMap<i64, u32> = HashMap::new();
	let mut user = Vec::new();

	let mut statement = index
		.db
		.prepare(&format!(
			r"
select
	r.mbid::varchar,
	ul.user_id::bigint,
	{weight}(ul.plays, s.center, s.low, s.high)::float
from user_listen ul
join user_stat s using (user_id)
join recording r using (recording_id)
semi join declared d on d.mbid::uuid = r.mbid
",
			weight = attraction::WEIGHT
		))
		.into_diagnostic()?;
	let mut row = statement.query([]).into_diagnostic()?;

	while let Some(row) = row.next().into_diagnostic()? {
		let mbid: String = row.get(0).into_diagnostic()?;
		let listener: i64 = row.get(1).into_diagnostic()?;
		let weight: f32 = row.get(2).into_diagnostic()?;

		let Ok(mbid) = mbid.parse() else {
			continue;
		};

		let dense = *dense.entry(listener).or_insert_with(|| {
			user.push(listener);
			u32::try_from(user.len() - 1).unwrap_or(u32::MAX)
		});

		listen.entry(mbid).or_default().push(Listener {
			user: dense,
			weight,
		});
	}

	let seed = entry
		.iter()
		.filter_map(|entry| {
			let mut listen = listen.remove(&entry.s)?;
			listen.sort_unstable_by_key(|listener| listener.user);

			Some(Seed {
				mbid: entry.s,
				q: entry.q,
				listener: listen,
			})
		})
		.collect();

	Ok(Library {
		seed,
		user,
		declared: entry.iter().map(|entry| entry.s).collect(),
	})
}
