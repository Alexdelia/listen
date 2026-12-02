use std::collections::HashMap;

use miette::IntoDiagnostic;

use crate::declaration::{Q, Source, value};

use super::{predict::Scored, preference::PREFERENCE};

pub(super) const NEAR: usize = 3;

#[derive(Default)]
pub(in crate::recommend) struct Profile(HashMap<u32, f32>);

impl Profile {
	pub(super) fn of_strength(strength: impl IntoIterator<Item = (u32, f32)>) -> Self {
		Self(strength.into_iter().collect())
	}

	pub(super) fn cosine(&self, other: &Self) -> f32 {
		let dot: f32 = self
			.0
			.iter()
			.filter_map(|(seed, strength)| other.0.get(seed).map(|other| strength * other))
			.sum();
		let norm = self.norm() * other.norm();

		if norm <= f32::EPSILON {
			return 0.0;
		}

		dot / norm
	}

	fn norm(&self) -> f32 {
		self.0
			.values()
			.map(|strength| strength * strength)
			.sum::<f32>()
			.sqrt()
	}
}

pub(in crate::recommend) struct Near {
	pub mbid: Source,
	pub q: Q,
}

pub(super) struct Shape {
	pub profile: Profile,
	pub near: Vec<Near>,
}

struct Link {
	seed: u32,
	mbid: Source,
	q: Q,
	strength: f32,
}

pub(super) fn of(db: &duckdb::Connection, pool: &[Scored]) -> miette::Result<HashMap<u32, Shape>> {
	db.execute_batch("create or replace temp table forecast_pool (recording_id uinteger);")
		.into_diagnostic()?;
	{
		let mut appender = db.appender("forecast_pool").into_diagnostic()?;
		for scored in pool {
			appender
				.append_row(duckdb::params![scored.recording_id])
				.into_diagnostic()?;
		}
		appender.flush().into_diagnostic()?;
	}

	let mut statement = db
		.prepare(&format!(
			r"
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
		))
		.into_diagnostic()?;

	let mut row = statement.query([]).into_diagnostic()?;
	let mut link: HashMap<u32, Vec<Link>> = HashMap::new();

	while let Some(row) = row.next().into_diagnostic()? {
		let candidate: i64 = row.get(0).into_diagnostic()?;
		let seed: i64 = row.get(1).into_diagnostic()?;
		let mbid: String = row.get(2).into_diagnostic()?;
		let q: Q = row.get(3).into_diagnostic()?;
		let strength: f32 = row.get(4).into_diagnostic()?;

		let (Ok(candidate), Ok(seed), Ok(mbid)) =
			(u32::try_from(candidate), u32::try_from(seed), mbid.parse())
		else {
			continue;
		};

		link.entry(candidate).or_default().push(Link {
			seed,
			mbid,
			q,
			strength,
		});
	}

	Ok(link
		.into_iter()
		.map(|(candidate, link)| (candidate, shape(link)))
		.collect())
}

fn shape(mut link: Vec<Link>) -> Shape {
	let profile = Profile::of_strength(link.iter().map(|link| (link.seed, link.strength)));

	link.retain(|link| value::weight(link.q).abs() > f32::EPSILON);
	link.sort_by(|a, b| pull(b).total_cmp(&pull(a)));

	Shape {
		profile,
		near: link
			.into_iter()
			.take(NEAR)
			.map(|link| Near {
				mbid: link.mbid,
				q: link.q,
			})
			.collect(),
	}
}

fn pull(link: &Link) -> f32 {
	(link.strength * value::weight(link.q)).abs()
}
