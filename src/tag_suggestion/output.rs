use std::iter;

use console::style;

use super::select::Suggestion;

pub(super) const LABEL: &str = "genre";
pub(super) const CARRIED: &str = "on musicbrainz";
pub(super) const UPVOTED: &str = "upvoted";

pub(super) fn rows(suggestions: &[Suggestion], upvoted: &[&str]) -> Vec<String> {
	if suggestions.is_empty() {
		return vec![format!(
			"{}  {}",
			style(&LABEL).bold(),
			style("nothing to suggest").dim()
		)];
	}

	iter::once(style(&LABEL).bold().to_string())
		.chain(
			items(suggestions)
				.into_iter()
				.zip(suggestions)
				.map(|(item, suggestion)| {
					if upvoted.contains(&suggestion.name.as_str()) {
						format!("  {item}  {}", style(&UPVOTED).bold().green())
					} else {
						format!("  {item}")
					}
				}),
		)
		.collect()
}

pub(super) fn items(suggestions: &[Suggestion]) -> Vec<String> {
	let width = suggestions
		.iter()
		.map(|suggestion| suggestion.name.chars().count())
		.max()
		.unwrap_or_default();

	suggestions
		.iter()
		.map(|suggestion| {
			let carried = if suggestion.carried {
				format!("  {}", style(&CARRIED).green())
			} else {
				String::new()
			};

			format!(
				"{name:<width$} {}{carried}",
				style(format!("{shown:>3}%", shown = percent(suggestion.score))).dim(),
				name = suggestion.name
			)
		})
		.collect()
}

pub(super) fn percent(score: f32) -> String {
	format!("{:.0}", score.clamp(0.0, 1.0) * 100.0)
}
