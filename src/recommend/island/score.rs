use miette::IntoDiagnostic;
use serde::Serialize;

use crate::declaration::Source;

use super::{
	super::{attraction, known_artist},
	cohort::Member,
	index::Index,
};

pub(super) const MIN_BACKER: u32 = 5;

pub(super) const MIN_DISTINCT_BACKER: u32 = 3;

pub(super) const PER_ISLAND: usize = 200;

#[derive(Clone, Copy)]
pub(super) struct Tuning {
	pub damp: f32,
	pub allow_known_artist: bool,
	pub backing: Backing,
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Backing {
	Head,
	Reach,
}

impl Backing {
	fn most_a_backer_counts(self) -> f64 {
		match self {
			Self::Head => 1.0,
			Self::Reach => f64::from(MIN_BACKER) / f64::from(MIN_DISTINCT_BACKER),
		}
	}
}

pub(super) struct Candidate {
	pub mbid: Source,
	pub score: f32,
	pub backer: u32,
	pub listener: u32,
	pub plays: u64,
}

pub(super) fn of(
	index: &Index,
	cohort: &[Vec<Member>],
	tuning: Tuning,
) -> miette::Result<Vec<Vec<Candidate>>> {
	known_artist::declare(&index.db, tuning.allow_known_artist)?;
	enlist(index, cohort)?;

	let mut statement = index.db.prepare(&ranked()).into_diagnostic()?;

	let mut row = statement
		.query(duckdb::params![
			tuning.backing.most_a_backer_counts(),
			MIN_BACKER,
			tuning.damp,
			i64::try_from(PER_ISLAND).unwrap_or(i64::MAX)
		])
		.into_diagnostic()?;

	collected(&mut row, cohort.len())
}

fn ranked() -> String {
	format!(
		r"
with usual_library as (
	select median(recording)::float as recording from user_stat
),
vote as (
	select
		ul.recording_id,
		c.island,
		c.weight as cohort_weight,
		c.liked_seed,
		{weight}(ul.plays, s.center, s.low, s.high) as attraction,
		sqrt(greatest(s.recording, 1) / u.recording) as breadth
	from user_listen ul
	cross join usual_library u
	join user_stat s using (user_id)
	join cohort c on c.user_id = ul.user_id
),
backing as (
	select
		recording_id,
		island,
		sum(cohort_weight * attraction / breadth) as weight,
		count(*) filter (where attraction > 0) as backer,
		sum(least(sqrt(liked_seed), ?)) filter (where attraction > 0) as reach
	from vote
	group by 1, 2
),
eligible as (
	select b.recording_id, b.island, b.weight, b.backer, r.mbid, l.listener, l.plays
	from backing b
	join recording r using (recording_id)
	join recording_listener l using (recording_id)
	where b.reach >= ?
		and b.weight > 0
		and not exists (select 1 from declared d where d.mbid::uuid = r.mbid)
		and not exists (
			select 1 from recording_artist ra
			semi join known_artist k on k.artist_mbid = ra.artist_mbid
			where ra.recording_id = b.recording_id
		)
),
scored as (
	select e.island, e.recording_id, e.mbid, e.backer, e.listener, e.plays,
		e.weight / pow(greatest(e.listener, 1), ?) as score
	from eligible e
),
per_artist as (
	select s.*,
		row_number() over (partition by ra.artist_mbid order by s.score desc, s.mbid) as rank
	from scored s
	join recording_artist ra using (recording_id)
),
best_of_artist as (
	select island, mbid, backer, listener, plays, score
	from per_artist
	group by all
	having max(rank) = 1
),
ranked as (
	select *, row_number() over (partition by island order by score desc, mbid) as position
	from best_of_artist
)
select island::bigint, mbid::varchar, score::float, backer::bigint, listener::bigint, plays::bigint
from ranked
where position <= ?
order by island, position
",
		weight = attraction::WEIGHT
	)
}

fn collected(row: &mut duckdb::Rows<'_>, island: usize) -> miette::Result<Vec<Vec<Candidate>>> {
	let mut candidate: Vec<Vec<Candidate>> = (0..island).map(|_| Vec::new()).collect();

	while let Some(row) = row.next().into_diagnostic()? {
		let island: i64 = row.get(0).into_diagnostic()?;
		let mbid: String = row.get(1).into_diagnostic()?;
		let score: f32 = row.get(2).into_diagnostic()?;
		let backer: i64 = row.get(3).into_diagnostic()?;
		let listener: i64 = row.get(4).into_diagnostic()?;
		let plays: i64 = row.get(5).into_diagnostic()?;

		let Ok(mbid) = mbid.parse() else {
			continue;
		};
		let Some(island) = usize::try_from(island)
			.ok()
			.and_then(|island| candidate.get_mut(island))
		else {
			continue;
		};

		island.push(Candidate {
			mbid,
			score,
			backer: u32::try_from(backer).unwrap_or(u32::MAX),
			listener: u32::try_from(listener).unwrap_or(u32::MAX),
			plays: u64::try_from(plays).unwrap_or(u64::MAX),
		});
	}

	Ok(candidate)
}

fn enlist(index: &Index, cohort: &[Vec<Member>]) -> miette::Result<()> {
	index.db.execute_batch(
		"create or replace temp table cohort (island ubigint, user_id bigint, weight float, liked_seed uinteger);",
	).into_diagnostic()?;

	let mut appender = index.db.appender("cohort").into_diagnostic()?;
	for (island, cohort) in cohort.iter().enumerate() {
		for member in cohort {
			appender
				.append_row(duckdb::params![
					island as u64,
					member.user,
					member.weight,
					member.liked_seed
				])
				.into_diagnostic()?;
		}
	}
	appender.flush().into_diagnostic()?;

	Ok(())
}
