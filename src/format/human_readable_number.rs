use console::style;

const GROUP: usize = 3;
const SEPARATOR: char = ' ';
const SCALE: [(u64, &str); 5] = [
	(1_000_000_000_000_000_000, "E"),
	(1_000_000_000_000_000, "P"),
	(1_000_000_000_000, "T"),
	(1_000_000_000, "B"),
	(1_000_000, "M"),
];

pub(crate) fn split(n: u64) -> (String, &'static str) {
	for (scale, unit) in SCALE {
		if n >= scale {
			return (scaled(n, scale), unit);
		}
	}

	(grouped(n), "")
}

pub(crate) fn text(n: u64) -> String {
	let (value, unit) = split(n);
	if unit.is_empty() {
		return value;
	}

	format!("{value}{}", style(&unit).dim())
}

fn scaled(n: u64, scale: u64) -> String {
	let tenth = n / (scale / 10);
	let whole = tenth / 10;
	let frac = tenth % 10;

	if frac == 0 {
		return whole.to_string();
	}

	format!("{whole}.{frac}")
}

fn grouped(n: u64) -> String {
	let digit = n.to_string();
	let mut out = String::with_capacity(digit.len() + digit.len() / GROUP);

	for (i, c) in digit.char_indices() {
		if i > 0 && (digit.len() - i).is_multiple_of(GROUP) {
			out.push(SEPARATOR);
		}
		out.push(c);
	}

	out
}
