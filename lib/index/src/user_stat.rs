use std::{io::Write, path::Path};

use console::style;

use super::{
	index::{
		self,
		layout::{USER_LISTEN, USER_STAT},
	},
	literal::literal,
	progress, query,
};

const LOW_QUANTILE: f32 = 0.05;
const CENTER_QUANTILE: f32 = 0.5;
const HIGH_QUANTILE: f32 = 0.99;

pub(super) fn derive(dir: &Path, keep: bool, err: &mut dyn Write) -> miette::Result<()> {
	if !index::predates_stat(dir) {
		return Ok(());
	}

	progress::say(
		err,
		style(
			"index predates listener stat, derived from its listen, \
		rebuild from a dump to fix",
		)
		.dim()
		.to_string(),
	)?;

	let db = index::session::of(dir)?;

	query::copy(
		&db,
		&dir.join(USER_STAT),
		&stat(&format!(
			"read_parquet({listen})",
			listen = literal(&format!("{}/{USER_LISTEN}/*.parquet", dir.display()))
		)),
		keep,
		err,
	)
}

#[must_use = "this is only the sql text, no stat exists until a session runs it"]
pub fn stat(source: &str) -> String {
	format!(
		"
with occurrence as (
	select user_id, plays, count(*)::bigint as recording
	from {source}
	group by 1, 2
),
whole as (
	select user_id, sum(recording) as recording, sum(plays::bigint * recording) as listen
	from occurrence
	group by 1
),
running as (
	select user_id,
		ln(greatest(plays, 1)) as x,
		sum(plays::bigint * recording) over w as reached
	from occurrence
	window w as (partition by user_id order by plays rows between unbounded preceding and current row)
)
select
	w.user_id::uinteger as user_id,
	min(case when r.reached >= {CENTER_QUANTILE} * w.listen then r.x end)::float as center,
	min(case when r.reached >= {LOW_QUANTILE} * w.listen then r.x end)::float as low,
	min(case when r.reached >= {HIGH_QUANTILE} * w.listen then r.x end)::float as high,
	w.recording::uinteger as recording
from running r
join whole w using (user_id)
group by 1, 5
"
	)
}
