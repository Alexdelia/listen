use console::style;
use listen_index as index;

use crate::format::human_readable_number;

use super::report_library::Library;

pub(super) fn line(meta: &index::Meta, library: &Library) -> Vec<String> {
	let mut line = vec![built(meta)];

	if meta.absorbed > 0 {
		line.push(covered(meta));
	}

	line.extend(meta.gap.iter().map(gap));

	if library.unsupported > 0 {
		line.push(unsupported_line(library));
	}

	line
}

fn built(meta: &index::Meta) -> String {
	format!(
		"index {}: {} {} {} {} {} {}",
		style(&meta.built).cyan(),
		style(&human_readable_number::text(meta.recording)).green(),
		style("recording").dim().green(),
		style(&human_readable_number::text(meta.user_listen)).magenta(),
		style("listen").dim().magenta(),
		style(&human_readable_number::text(meta.user)).cyan(),
		style("user").dim().cyan()
	)
}

fn covered(meta: &index::Meta) -> String {
	format!(
		"covered to {} {} {} {}",
		style(day(meta.covered())).cyan(),
		style("after").dim(),
		style(&meta.absorbed).cyan(),
		style("incremental").dim()
	)
}

fn gap(gap: &index::Gap) -> String {
	format!(
		"{} {} {} {} {}",
		style("gap").yellow(),
		style("from").dim(),
		style(day(&gap.from)).cyan(),
		style("to").dim(),
		style(day(&gap.to)).cyan()
	)
}

fn unsupported_line(library: &Library) -> String {
	let unsupported = library.unsupported;

	format!(
		"{unsupported}{}{declared} {}",
		style("/").dim(),
		style("declared recording have no listener in the index").dim(),
		declared = library.seed.saturating_add(library.unsupported)
	)
}

fn day(timestamp: &str) -> &str {
	timestamp.split(' ').next().unwrap_or(timestamp)
}
