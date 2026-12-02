use console::style;

use crate::r#match::{duration, verify::Info};

use super::unknown::UNKNOWN;

pub(in crate::r#match) fn found(info: &Info, length: i64) {
	let delta_str = info.duration.map_or_else(String::default, |dur| {
		let delta = dur - length;
		if delta == 0 {
			return String::default();
		}

		format!(" {:+}{}", style(&delta).red(), style("s").dim().red())
	});

	println!(
		"{} {} {} {}{delta_str}",
		style(&info.track.as_deref().unwrap_or(UNKNOWN)).bold(),
		style("-").dim(),
		style(&info.artist.as_deref().unwrap_or(UNKNOWN)).bold(),
		style(&duration::fmt(info.duration)).cyan()
	);
}
