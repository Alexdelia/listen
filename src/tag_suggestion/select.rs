use std::collections::{HashMap, HashSet};

const LIMIT: usize = 8;

#[derive(Debug, PartialEq)]
pub(super) struct Suggestion {
	pub carried: bool,
	pub name: String,
	pub score: f32,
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

	suggestions.sort_by(|left, right| {
		right
			.score
			.total_cmp(&left.score)
			.then_with(|| left.name.cmp(&right.name))
	});
	suggestions.truncate(LIMIT);

	suggestions
}
