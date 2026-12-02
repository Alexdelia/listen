use miette::IntoDiagnostic;

use crate::declaration::{Q, Q_MAX, Source, value};

use super::preference::PREFERENCE;

pub(super) const MIN_SUPPORT: u32 = 5;

pub(super) const NEUTRAL_PRIOR: f32 = 10.0;

#[derive(Clone, Copy)]
pub(in crate::recommend) struct Scored {
	pub recording_id: u32,
	pub mbid: Source,
	pub raw: f32,
	pub support: u32,
}

#[derive(Clone, Copy, Default)]
pub(super) struct Point {
	pub mbid: Source,
	pub q: Q,
	pub raw: f32,
}

pub(super) fn weight_list() -> String {
	let weight: Vec<String> = (0..=Q_MAX).map(|q| value::weight(q).to_string()).collect();

	format!("[{}]", weight.join(", "))
}

pub(super) fn prepare(db: &duckdb::Connection) -> miette::Result<()> {
	db.execute_batch(&format!(
		r"
create or replace temp table forecast_declared as
	select r.recording_id, d.q
	from declared d join recording r on r.mbid = d.mbid::uuid;
create or replace temp table forecast_declared_listen as
	select ul.user_id, sd.recording_id, sd.q, {PREFERENCE}(ul.plays, s.center) as preference
	from user_listen ul
	join user_stat s using (user_id)
	join forecast_declared sd using (recording_id);
create or replace temp table forecast_spread as
	select recording_id, sqrt(sum(preference * preference)) as spread
	from forecast_declared_listen
	group by 1;
create or replace temp table forecast_listener as
	select l.user_id,
		sum(l.preference * {weight}[l.q + 1] / p.spread) as taste,
		sum(l.preference / p.spread) as taste_scale
	from forecast_declared_listen l
	join forecast_spread p using (recording_id)
	where l.preference > 0
	group by 1;
",
		weight = weight_list()
	))
	.into_diagnostic()?;

	Ok(())
}

pub(super) fn candidates(db: &duckdb::Connection) -> miette::Result<Vec<Scored>> {
	let neutral = f32::from(value::NEUTRAL);
	let mut statement = db.prepare(&format!(
		r"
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
select recording_id::bigint, mbid::varchar, ({neutral} + {neutral} * predicted)::float, support::bigint
from best
"
	)).into_diagnostic()?;

	let mut row = statement
		.query(duckdb::params![MIN_SUPPORT])
		.into_diagnostic()?;
	let mut scored = Vec::new();

	while let Some(row) = row.next().into_diagnostic()? {
		let recording_id: i64 = row.get(0).into_diagnostic()?;
		let mbid: String = row.get(1).into_diagnostic()?;
		let raw: f32 = row.get(2).into_diagnostic()?;
		let support: i64 = row.get(3).into_diagnostic()?;

		let (Ok(recording_id), Ok(mbid)) = (u32::try_from(recording_id), mbid.parse()) else {
			continue;
		};

		scored.push(Scored {
			recording_id,
			mbid,
			raw,
			support: u32::try_from(support).unwrap_or(u32::MAX),
		});
	}

	Ok(scored)
}

pub(super) fn rated(db: &duckdb::Connection, rated: &[(Source, Q)]) -> miette::Result<Vec<Point>> {
	db.execute_batch("create or replace temp table forecast_rated (mbid varchar, q utinyint);")
		.into_diagnostic()?;
	{
		let mut appender = db.appender("forecast_rated").into_diagnostic()?;
		for (mbid, q) in rated {
			appender
				.append_row(duckdb::params![mbid.to_string(), q])
				.into_diagnostic()?;
		}
		appender.flush().into_diagnostic()?;
	}

	let neutral = f32::from(value::NEUTRAL);
	let mut statement = db
		.prepare(&format!(
			r"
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
		))
		.into_diagnostic()?;

	let mut row = statement.query([]).into_diagnostic()?;
	let mut point = Vec::new();

	while let Some(row) = row.next().into_diagnostic()? {
		let mbid: String = row.get(0).into_diagnostic()?;
		let Ok(mbid) = mbid.parse() else {
			continue;
		};

		point.push(Point {
			mbid,
			q: row.get(1).into_diagnostic()?,
			raw: row.get(2).into_diagnostic()?,
		});
	}

	Ok(point)
}
