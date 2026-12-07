use std::collections::{HashMap, HashSet};

use crate::tag_suggestion::select::{Suggestion, select};

fn genres(scored: &[(&str, f32)]) -> HashMap<String, f32> {
	scored
		.iter()
		.map(|&(name, score)| (name.to_owned(), score))
		.collect()
}

fn names(suggestions: &[Suggestion]) -> Vec<&str> {
	suggestions
		.iter()
		.map(|suggestion| suggestion.name.as_str())
		.collect()
}

#[test]
fn even_a_barely_scored_genre_is_suggested() {
	let selected = select(genres(&[("vaporwave", 0.01)]), &HashSet::new());

	assert_eq!(names(&selected), ["vaporwave"]);
}

#[test]
fn suggestions_come_out_most_confident_first() {
	let selected = select(
		genres(&[("city pop", 0.3), ("vaporwave", 0.7), ("future funk", 0.4)]),
		&HashSet::new(),
	);

	assert_eq!(names(&selected), ["vaporwave", "future funk", "city pop"]);
}

#[test]
fn no_more_than_eight_suggestions_are_kept() {
	let many = (0_u8..12)
		.map(|i| (format!("genre {i:02}"), 0.9 - f32::from(i) / 100.0))
		.collect::<HashMap<_, _>>();

	let selected = select(many, &HashSet::new());

	assert_eq!(selected.len(), 8);
	assert_eq!(selected[0].name, "genre 00");
	assert_eq!(selected[7].name, "genre 07");
}

#[test]
fn a_genre_the_recording_already_carries_on_musicbrainz_is_kept_and_marked() {
	let carried = HashSet::from(["vaporwave".to_owned()]);

	let selected = select(
		genres(&[("vaporwave", 0.9), ("future funk", 0.4)]),
		&carried,
	);

	assert_eq!(names(&selected), ["vaporwave", "future funk"]);
	assert!(selected[0].carried);
	assert!(!selected[1].carried);
}

#[test]
fn genres_scored_alike_come_out_by_name() {
	let selected = select(
		genres(&[("vaporwave", 0.5), ("city pop", 0.5)]),
		&HashSet::new(),
	);

	assert_eq!(names(&selected), ["city pop", "vaporwave"]);
}
