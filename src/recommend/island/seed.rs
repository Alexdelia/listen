use std::collections::HashMap;

use miette::IntoDiagnostic as _;

use crate::{
	declaration::{Entry, Quality, Source, value},
	recommend::count::real,
};

use super::{
	super::{attraction, declared},
	index::Index,
};

pub(super) struct Listener {
	pub user: u32,
	pub weight: f32,
}

pub(super) struct Seed {
	pub listener: Vec<Listener>,
	pub mbid: Source,
	pub quality: Quality,
}

pub(super) struct Library {
	pub declared: Vec<Source>,
	pub seed: Vec<Seed>,
	pub user: Vec<i64>,
}

pub(super) struct Heard {
	pub mbid: String,
	pub user: i64,
	pub weight: f32,
}

impl Seed {
	pub(super) fn weight(&self) -> f32 {
		value::weight(self.quality)
	}
}

impl Library {
	pub(super) fn quality(&self) -> f32 {
		mean_q(self.seed.iter())
	}

	pub(super) const fn unsupported(&self) -> usize {
		self.declared.len().saturating_sub(self.seed.len())
	}
}

pub(super) fn mean_q<'seed>(seed: impl Iterator<Item = &'seed Seed>) -> f32 {
	let (sum, count) = seed.fold((0.0, 0_usize), |(sum, count), one| {
		(sum + f32::from(one.quality), count.saturating_add(1))
	});

	if count == 0 {
		return 0.0;
	}

	sum / real(count)
}

pub(super) fn load(entry: &[Entry], index: &Index) -> miette::Result<Library> {
	declared::table(&index.db, entry)
		.map_or_else(Err, |()| heard(index))
		.map(|heard| library(entry, &heard))
}

pub(super) fn library(entry: &[Entry], heard: &[Heard]) -> Library {
	let mut listen: HashMap<Source, Vec<Listener>> = HashMap::new();
	let mut dense: HashMap<i64, u32> = HashMap::new();
	let mut user = Vec::new();

	for row in heard {
		let Ok(mbid) = row.mbid.parse() else {
			continue;
		};

		let id = *dense.entry(row.user).or_insert_with(|| {
			let next = u32::try_from(user.len()).unwrap_or(u32::MAX);
			user.push(row.user);
			next
		});

		listen.entry(mbid).or_default().push(Listener {
			user: id,
			weight: row.weight,
		});
	}

	Library {
		declared: entry.iter().map(|each| each.source).collect(),
		seed: entry
			.iter()
			.filter_map(|each| {
				let mut listener = listen.remove(&each.source)?;
				listener.sort_unstable_by_key(|one| one.user);

				Some(Seed {
					listener,
					mbid: each.source,
					quality: each.quality,
				})
			})
			.collect(),
		user,
	}
}

fn heard(index: &Index) -> miette::Result<Vec<Heard>> {
	index
		.db
		.prepare(&format!(
			"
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
		.into_diagnostic()
		.map_or_else(Err, |mut statement| {
			statement
				.query_map([], |row| {
					row.get(0).map_or_else(Err, |mbid| {
						row.get(1).map_or_else(Err, |user| {
							row.get(2).map(|weight| Heard { mbid, user, weight })
						})
					})
				})
				.into_diagnostic()
				.map_or_else(Err, |row| {
					row.collect::<Result<Vec<_>, _>>().into_diagnostic()
				})
		})
}
