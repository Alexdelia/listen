use miette::IntoDiagnostic as _;

use crate::declaration::{Source, value};

use super::{
	super::{pair::pair, preference::PREFERENCE},
	prior::NEUTRAL_PRIOR,
};

pub(in crate::recommend::forecast) const MIN_SUPPORT: u32 = 5;

const BEST_PER_ARTIST: &str = "
eligible as (
	select s.recording_id, s.predicted, s.support, r.mbid
	from scored s
	join recording r using (recording_id)
	where s.predicted is not null
		and not isnan(s.predicted)
		and not exists (select 1 from forecast_declared d where d.recording_id = s.recording_id)
		and not exists (
			select 1 from recording_artist ra
			semi join known_artist k on k.artist_mbid = ra.artist_mbid
			where ra.recording_id = s.recording_id
		)
),
per_artist as (
	select e.*,
		row_number() over (partition by ra.artist_mbid order by e.predicted desc, e.mbid) as rank
	from eligible e
	join recording_artist ra using (recording_id)
),
best as (
	select recording_id, mbid, predicted, support
	from per_artist
	group by all
	having max(rank) = 1
)
";

#[derive(Clone, Copy)]
pub(in crate::recommend::forecast) struct Scored {
	pub mbid: Source,
	pub raw: f32,
	pub recording_id: u32,
	pub support: u32,
}

struct Fetched {
	mbid: String,
	raw: f32,
	recording_id: i64,
	support: i64,
}

pub(in crate::recommend::forecast) fn candidates(
	db: &duckdb::Connection,
) -> miette::Result<Vec<Scored>> {
	fetched_list(db)
		.into_diagnostic()
		.map(|fetched| fetched.iter().filter_map(scored).collect())
}

fn fetch(row: &duckdb::Row<'_>) -> duckdb::Result<Fetched> {
	pair(row.get(0), pair(row.get(1), pair(row.get(2), row.get(3)))).map(
		|(recording_id, (mbid, (raw, support)))| Fetched {
			mbid,
			raw,
			recording_id,
			support,
		},
	)
}

fn fetched_list(db: &duckdb::Connection) -> duckdb::Result<Vec<Fetched>> {
	db.prepare(&query()).map_or_else(Err, |mut statement| {
		statement
			.query_map(duckdb::params![MIN_SUPPORT], fetch)
			.map_or_else(Err, Iterator::collect)
	})
}

fn query() -> String {
	let neutral = f32::from(value::NEUTRAL);

	format!(
		"
with listen as (
	select ul.recording_id, {PREFERENCE}(ul.plays, s.center) as preference, l.taste, l.taste_scale
	from user_listen ul
	join user_stat s using (user_id)
	join forecast_listener l using (user_id)
),
scored as (
	select recording_id,
		sum(preference * taste) / (sum(abs(preference) * taste_scale) + {NEUTRAL_PRIOR}) as predicted,
		count(*) filter (where preference > 0) as support
	from listen
	group by 1
	having count(*) filter (where preference > 0) >= ?
),
{BEST_PER_ARTIST}
select recording_id::bigint, mbid::varchar, ({neutral} + {neutral} * predicted)::float, support::bigint
from best
"
	)
}

fn scored(fetched: &Fetched) -> Option<Scored> {
	u32::try_from(fetched.recording_id)
		.ok()
		.zip(fetched.mbid.parse().ok())
		.map(|(recording_id, mbid)| Scored {
			mbid,
			raw: fetched.raw,
			recording_id,
			support: u32::try_from(fetched.support).unwrap_or(u32::MAX),
		})
}
