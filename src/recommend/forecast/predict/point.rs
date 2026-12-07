use miette::IntoDiagnostic as _;

use crate::declaration::{Quality, Source, value};

use super::{
	super::{pair::pair, preference::PREFERENCE},
	prior::NEUTRAL_PRIOR,
	weight::weight_list,
};

#[derive(Clone, Copy, Default)]
pub(in crate::recommend::forecast) struct Point {
	pub mbid: Source,
	pub quality: Quality,
	pub raw: f32,
}

struct Fetched {
	mbid: String,
	quality: Quality,
	raw: f32,
}

pub(in crate::recommend::forecast) fn rated(
	db: &duckdb::Connection,
	rating: &[(Source, Quality)],
) -> miette::Result<Vec<Point>> {
	declare_rated(db, rating)
		.map_or_else(Err, |()| fetched_list(db))
		.into_diagnostic()
		.map(|fetched| fetched.iter().filter_map(point).collect())
}

fn declare_rated(db: &duckdb::Connection, rating: &[(Source, Quality)]) -> duckdb::Result<()> {
	db.execute_batch("create or replace temp table forecast_rated (mbid varchar, q utinyint);")
		.map_or_else(Err, |()| db.appender("forecast_rated"))
		.map_or_else(Err, |mut appender| {
			rating
				.iter()
				.try_for_each(|&(mbid, quality)| {
					appender.append_row(duckdb::params![mbid.to_string(), quality])
				})
				.map_or_else(Err, |()| appender.flush())
		})
}

fn fetch(row: &duckdb::Row<'_>) -> duckdb::Result<Fetched> {
	pair(row.get(0), pair(row.get(1), row.get(2))).map(|(mbid, (quality, raw))| Fetched {
		mbid,
		quality,
		raw,
	})
}

fn fetched_list(db: &duckdb::Connection) -> duckdb::Result<Vec<Fetched>> {
	db.prepare(&query()).map_or_else(Err, |mut statement| {
		statement
			.query_map([], fetch)
			.map_or_else(Err, Iterator::collect)
	})
}

fn point(fetched: &Fetched) -> Option<Point> {
	fetched.mbid.parse().ok().map(|mbid| Point {
		mbid,
		quality: fetched.quality,
		raw: fetched.raw,
	})
}

fn query() -> String {
	let neutral = f32::from(value::NEUTRAL);

	format!(
		"
with rated as (
	select r.recording_id, sr.mbid, sr.q
	from forecast_rated sr join recording r on r.mbid = sr.mbid::uuid
),
listen as (
	select rt.recording_id, rt.mbid, rt.q, {PREFERENCE}(ul.plays, s.center) as preference,
		l.taste, l.taste_scale, p.spread
	from user_listen ul
	join rated rt using (recording_id)
	join user_stat s using (user_id)
	join forecast_listener l using (user_id)
	join forecast_spread p using (recording_id)
),
left_out as (
	select recording_id, mbid, q, preference,
		taste - greatest(preference, 0) * {weight}[q + 1] / spread as taste,
		taste_scale - greatest(preference, 0) / spread as taste_scale
	from listen
),
judged as (
	select any_value(mbid) as mbid, any_value(q) as q,
		sum(preference * taste) / (sum(abs(preference) * taste_scale) + {NEUTRAL_PRIOR}) as predicted
	from left_out
	group by recording_id
)
select mbid, q::utinyint, ({neutral} + {neutral} * predicted)::float
from judged
where predicted is not null and not isnan(predicted)
",
		weight = weight_list()
	)
}
