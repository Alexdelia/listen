use miette::IntoDiagnostic;

use crate::declaration::{Q_MAX, value};

pub(super) const ONE_PLAY: f32 = 45.0;

pub(super) const PREFERENCE: &str = "forecast_preference";

const VALUE: &str = "forecast_value";

pub(super) fn declare(db: &duckdb::Connection) -> miette::Result<()> {
	let neutral = f32::from(value::NEUTRAL);
	let top = f32::from(value::from_q(Q_MAX));

	db.execute_batch(&format!(
		r"
create or replace macro {VALUE}(plays, center) as
	case when plays <= 1 then {ONE_PLAY}
	else least({top}, {ONE_PLAY} + ({top} - {ONE_PLAY}) * ln(plays) / greatest(center, ln(2)))
	end;
create or replace macro {PREFERENCE}(plays, center) as
	({VALUE}(plays, center) - {neutral}) / {neutral};
"
	))
	.into_diagnostic()?;

	Ok(())
}
