use miette::miette;

const SUB_SECOND: char = '.';
const FIELD: char = '-';
const DIGIT: usize = 14;

pub(super) struct Published {
	pub number: u32,
	pub reach: u64,
}

pub(super) fn reach(timestamp: &str) -> miette::Result<u64> {
	key(timestamp).ok_or_else(|| unreadable(timestamp))
}

fn unreadable(timestamp: &str) -> miette::Report {
	miette!(
		help = "delete the index to build it again from a dump",
		"cannot read the timestamp {timestamp}"
	)
}

pub(super) fn key(timestamp: &str) -> Option<u64> {
	let whole = timestamp
		.split_once(SUB_SECOND)
		.map_or(timestamp, |(whole, _fraction)| whole);
	let digit: String = whole
		.chars()
		.filter(char::is_ascii_digit)
		.take(DIGIT)
		.collect();

	if digit.len() != DIGIT {
		return None;
	}

	digit.parse().ok()
}

pub(super) fn published(name: &str, prefix: &str, suffix: &str) -> Option<Published> {
	let mut field = name
		.strip_prefix(prefix)?
		.strip_suffix(suffix)?
		.split(FIELD);

	let number = field.next().and_then(|first| first.parse().ok())?;
	let date = field.next()?;
	let time = field.next()?;

	Some(Published {
		number,
		reach: format!("{date}{time}").parse().ok()?,
	})
}
