use miette::IntoDiagnostic as _;

use crate::declaration::value;

pub(super) const WEIGHT: &str = "attraction_weight";

pub(super) const VALUE: &str = "attraction_value";

const CENTER_ROOM_RATIO: f32 = 2.0;
const SPAN_PER_ROOM: f32 = 3.0;
const SPAN_HALF_RATIO: f32 = 3.0;
const REACH: f32 = 50.0;
const REPEL: f32 = 25.0;
const EPSILON: f32 = 1e-6;

const TRIAL_PLAY: u16 = 1;
const ADOPT_MIN_PLAY: u16 = 4;
pub(super) const ADOPT_MAX_PLAY: u16 = 12;

const ROOM: &str = "attraction_room";
const ADOPT: &str = "attraction_adopt";

pub(super) fn declare(db: &duckdb::Connection) -> miette::Result<()> {
	let neutral = f32::from(value::NEUTRAL);
	let room = CENTER_ROOM_RATIO.ln();
	let span_half = SPAN_HALF_RATIO.ln();
	let trial = f32::from(TRIAL_PLAY).ln();
	let adopt_min = f32::from(ADOPT_MIN_PLAY).ln();
	let adopt_max = f32::from(ADOPT_MAX_PLAY).ln();

	db.execute_batch(&format!(
		"
create or replace macro {ROOM}(low, high) as
	least({room}, (high - low) / {SPAN_PER_ROOM});
create or replace macro {ADOPT}(center, low, high) as
	least(
		greatest(
			least(greatest(center, {adopt_min}), {adopt_max}),
			{trial} + {ROOM}(low, high)
		),
		high - {ROOM}(low, high)
	);
create or replace macro {VALUE}(plays, center, low, high) as
	{neutral} + (
		case when ln(greatest(plays, 1)) >= {ADOPT}(center, low, high)
			then {REACH} * least(
				(ln(greatest(plays, 1)) - {ADOPT}(center, low, high))
					/ greatest(high - {ADOPT}(center, low, high), {EPSILON}),
				1
			)
			else {REPEL} * greatest(
				(ln(greatest(plays, 1)) - {ADOPT}(center, low, high))
					/ greatest({ADOPT}(center, low, high) - {trial}, {EPSILON}),
				-1
			)
		end
	) * ((high - low) / ((high - low) + {span_half}));
create or replace macro {WEIGHT}(plays, center, low, high) as
	({VALUE}(plays, center, low, high) - {neutral}) / {neutral};
"
	))
	.into_diagnostic()?;

	Ok(())
}
