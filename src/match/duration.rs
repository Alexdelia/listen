const HALF_SECOND_MS: u32 = 500;
const MS_PER_SECOND: u32 = 1000;
const SECOND_PER_MINUTE: i64 = 60;
const UNKNOWN: &str = "?:??";

pub(super) fn round_sec(ms: u32) -> i64 {
	i64::from(ms.saturating_add(HALF_SECOND_MS).div_euclid(MS_PER_SECOND))
}

pub(super) fn fmt(sec: Option<i64>) -> String {
	match sec {
		Some(whole) if whole >= 0 => format!(
			"{}:{:02}",
			whole.div_euclid(SECOND_PER_MINUTE),
			whole.rem_euclid(SECOND_PER_MINUTE)
		),
		_ => UNKNOWN.to_owned(),
	}
}
