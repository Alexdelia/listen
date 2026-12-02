use console::style;

use crate::args::RecommendSort;

use super::Report;

pub(super) fn header(report: &Report) -> String {
	let scope = match report.sort {
		RecommendSort::Popularity => format!(
			"{ranked} listened of {total} recording",
			ranked = report.ranked,
			total = report.recording
		),
		RecommendSort::Newest => format!(
			"{dated} dated of {total} recording",
			dated = report.dated,
			total = report.recording
		),
	};

	format!("{} {}", style(&report.artist).bold(), style(&scope).dim())
}
