use std::collections::HashMap;

use miette::IntoDiagnostic as _;

use crate::declaration::{Quality, Source, value};

use super::{pair::pair, predict::Scored, preference::PREFERENCE, profile::Profile};

pub(super) const NEAR: usize = 3;

struct Fetched {
	candidate: i64,
	mbid: String,
	quality: Quality,
	seed: i64,
	strength: f32,
}

struct Link {
	mbid: Source,
	quality: Quality,
	seed: u32,
	strength: f32,
}

pub(super) struct Near {
	pub mbid: Source,
	pub quality: Quality,
}

pub(super) struct Shape {
	pub near: Vec<Near>,
	pub profile: Profile,
}

pub(super) fn of(db: &duckdb::Connection, pool: &[Scored]) -> miette::Result<HashMap<u32, Shape>> {
	declare_pool(db, pool)
		.map_or_else(Err, |()| fetched_list(db))
		.into_diagnostic()
		.map(|fetched| shape_table(&fetched))
}

fn declare_pool(db: &duckdb::Connection, pool: &[Scored]) -> duckdb::Result<()> {
	db.execute_batch("create or replace temp table forecast_pool (recording_id uinteger);")
		.map_or_else(Err, |()| db.appender("forecast_pool"))
		.map_or_else(Err, |mut appender| {
			pool.iter()
				.try_for_each(|scored| appender.append_row(duckdb::params![scored.recording_id]))
				.map_or_else(Err, |()| appender.flush())
		})
}

fn fetch(row: &duckdb::Row<'_>) -> duckdb::Result<Fetched> {
	pair(
		row.get(0),
		pair(row.get(1), pair(row.get(2), pair(row.get(3), row.get(4)))),
	)
	.map(|(candidate, (seed, (mbid, (quality, strength))))| Fetched {
		candidate,
		mbid,
		quality,
		seed,
		strength,
	})
}

fn fetched_list(db: &duckdb::Connection) -> duckdb::Result<Vec<Fetched>> {
	db.prepare(&query()).map_or_else(Err, |mut statement| {
		statement
			.query_map([], fetch)
			.map_or_else(Err, Iterator::collect)
	})
}

fn link(fetched: &Fetched) -> Option<(u32, Link)> {
	u32::try_from(fetched.candidate)
		.ok()
		.zip(u32::try_from(fetched.seed).ok())
		.zip(fetched.mbid.parse().ok())
		.map(|((candidate, seed), mbid)| {
			(
				candidate,
				Link {
					mbid,
					quality: fetched.quality,
					seed,
					strength: fetched.strength,
				},
			)
		})
}

fn pull(link: &Link) -> f32 {
	(link.strength * value::weight(link.quality)).abs()
}

fn query() -> String {
	format!(
		"
with pool_listen as (
	select ul.user_id, ul.recording_id, {PREFERENCE}(ul.plays, s.center) as preference
	from user_listen ul
	join user_stat s using (user_id)
	semi join forecast_pool p using (recording_id)
)
select c.recording_id::bigint, d.recording_id::bigint, r.mbid::varchar, any_value(d.q)::utinyint,
	sum(c.preference * d.preference / p.spread)::float
from pool_listen c
join forecast_declared_listen d using (user_id)
join forecast_spread p on p.recording_id = d.recording_id
join recording r on r.recording_id = d.recording_id
where c.preference > 0 and d.preference > 0
group by c.recording_id, d.recording_id, r.mbid
"
	)
}

fn shape(mut linked: Vec<Link>) -> Shape {
	let profile = Profile::of_strength(linked.iter().map(|one| (one.seed, one.strength)));

	linked.retain(|one| value::weight(one.quality).abs() > f32::EPSILON);
	linked.sort_by(|left, right| pull(right).total_cmp(&pull(left)));

	Shape {
		near: linked
			.into_iter()
			.take(NEAR)
			.map(|one| Near {
				mbid: one.mbid,
				quality: one.quality,
			})
			.collect(),
		profile,
	}
}

fn shape_table(fetched_list: &[Fetched]) -> HashMap<u32, Shape> {
	let mut linked: HashMap<u32, Vec<Link>> = HashMap::new();

	for (candidate, one) in fetched_list.iter().filter_map(link) {
		linked.entry(candidate).or_default().push(one);
	}

	linked
		.into_iter()
		.map(|(candidate, list)| (candidate, shape(list)))
		.collect()
}
