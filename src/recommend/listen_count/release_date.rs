use std::str::FromStr;

use chrono::NaiveDate;

const FIRST_MONTH: u32 = 1;
const FIRST_DAY: u32 = 1;

pub(super) fn release_date(date: &str) -> Option<NaiveDate> {
	let mut part = date.split('-');

	let year = part.next().and_then(number)?;
	let month = part.next().and_then(number).unwrap_or(FIRST_MONTH);
	let day = part.next().and_then(number).unwrap_or(FIRST_DAY);

	NaiveDate::from_ymd_opt(year, month, day)
}

fn number<T>(part: &str) -> Option<T>
where
	T: FromStr,
{
	part.parse().ok()
}
