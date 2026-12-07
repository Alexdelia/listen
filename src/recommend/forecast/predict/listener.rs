use miette::IntoDiagnostic as _;

use super::{super::preference::PREFERENCE, weight::weight_list};

pub(in crate::recommend::forecast) fn prepare(db: &duckdb::Connection) -> miette::Result<()> {
	db.execute_batch(&format!(
		"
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
	.into_diagnostic()
}
