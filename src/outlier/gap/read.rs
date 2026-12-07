use std::io::Write;

use jiff::{Timestamp, fmt::strtime};
use listen_clock::Clock;
use listen_index::own::Gap;

use crate::{outlier::age, utc_stamp};

use super::{
	cover::{Covered, Window},
	say::{Hole, holed, unreadable},
};

const OFFSET: &str = "%Y-%m-%d %H:%M:%S%.f %:z";
const OFFSET_WITHOUT_COLON: &str = "%Y-%m-%d %H:%M:%S%.f %z";
const NAIVE: &str = "%Y-%m-%d %H:%M:%S%.f";

pub(in crate::outlier) fn covered(
	clock: &dyn Clock,
	out: &mut dyn Write,
	err: &mut dyn Write,
	ago: u64,
	gap_list: &[Gap],
) -> miette::Result<Covered> {
	let mut window = Vec::with_capacity(gap_list.len());
	let mut hole = Vec::with_capacity(gap_list.len());

	for gap in gap_list {
		match read(clock, gap)? {
			Some(found) => {
				hole.push(Hole {
					day: found.days(),
					gap,
				});
				window.push(found);
			}
			None => unreadable(err, gap)?,
		}
	}

	holed(out, &hole)?;

	Ok(Covered { ago, gap: window })
}

fn read(clock: &dyn Clock, gap: &Gap) -> miette::Result<Option<Window>> {
	let Some((from, to)) = seconds(&gap.from).zip(seconds(&gap.to)) else {
		return Ok(None);
	};
	let now = age::now(clock)?;

	Ok(Some(Window {
		from: age::days_between(now, from),
		to: age::days_between(now, to),
	}))
}

pub(in crate::outlier) fn seconds(stamp: &str) -> Option<i64> {
	[OFFSET, OFFSET_WITHOUT_COLON]
		.into_iter()
		.find_map(|format| offset(format, stamp))
		.or_else(|| utc_stamp::read(NAIVE, stamp))
		.map(Timestamp::as_second)
}

fn offset(format: &str, stamp: &str) -> Option<Timestamp> {
	strtime::parse(format, stamp)
		.and_then(|parsed| parsed.to_timestamp())
		.ok()
}
