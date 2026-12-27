use duckdb::Connection;

pub(crate) const MIB: u64 = 1 << 20;
pub(crate) const GIB: u64 = 1 << 30;

const SHARE_PERCENT: u64 = 75;
const FALLBACK: u64 = 4 * GIB;

pub(crate) fn offered(db: &Connection) -> u64 {
	let said: String = db
		.query_row("select current_setting('memory_limit')", [], |row| {
			row.get(0)
		})
		.unwrap_or_default();

	parse(&said).unwrap_or(FALLBACK)
}

pub(crate) const fn share(offered: u64) -> u64 {
	offered.saturating_mul(SHARE_PERCENT).div_euclid(100)
}

pub(crate) fn limit(memory: u64) -> String {
	format!("{mib}MiB", mib = memory.div_euclid(MIB).max(1))
}

pub(crate) fn parse(said: &str) -> Option<u64> {
	let cut = said.find(|each: char| !each.is_ascii_digit() && each != '.')?;
	let (amount, unit) = said.split_at(cut);
	let factor = scale(unit.trim())?;

	let (whole, fraction) = amount.split_once('.').unwrap_or((amount, ""));
	let whole_part: u64 = whole.parse().ok()?;
	let tenth: u64 = match fraction.get(..1) {
		Some(first) => first.parse().ok()?,
		None => 0,
	};

	Some(
		whole_part
			.saturating_mul(factor)
			.saturating_add(tenth.saturating_mul(factor).div_euclid(10)),
	)
}

fn scale(unit: &str) -> Option<u64> {
	match unit {
		"B" | "bytes" => Some(1),
		"KiB" => Some(1 << 10),
		"MiB" => Some(MIB),
		"GiB" => Some(GIB),
		"TiB" => Some(1 << 40),
		_ => None,
	}
}
