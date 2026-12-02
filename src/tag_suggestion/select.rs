use std::collections::{HashMap, HashSet};

const LIMIT: usize = 8;

#[derive(Debug, PartialEq)]
pub(super) struct Suggestion {
	pub(super) name: String,
	pub(super) score: f32,
	pub(super) carried: bool,
}

pub(super) fn select(genres: HashMap<String, f32>, carried: &HashSet<String>) -> Vec<Suggestion> {
	let mut suggestions = genres
		.into_iter()
		.map(|(name, score)| Suggestion {
			carried: carried.contains(&name),
			name,
			score,
		})
		.collect::<Vec<_>>();

	suggestions.sort_by(|a, b| {
		b.score
			.total_cmp(&a.score)
			.then_with(|| a.name.cmp(&b.name))
	});
	suggestions.truncate(LIMIT);

	suggestions
}
