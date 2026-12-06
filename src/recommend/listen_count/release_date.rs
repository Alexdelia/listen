use std::str::FromStr;

use jiff::civil::Date;

const FIRST_MONTH: u32 = 1;
const FIRST_DAY: u32 = 1;

pub(super) fn release_date(date: &str) -> Option<Date> {
	let mut part = date.split('-');

	let year: i32 = part.next().and_then(number)?;
	let month = part.next().and_then(number).unwrap_or(FIRST_MONTH);
	let day = part.next().and_then(number).unwrap_or(FIRST_DAY);

	Date::new(
		year.try_into().ok()?,
		month.try_into().ok()?,
		day.try_into().ok()?,
	)
	.ok()
}

fn number<T>(part: &str) -> Option<T>
where
	T: FromStr,
{
	part.parse().ok()
}
