use std::collections::{HashMap, HashSet};

use crate::tag_suggestion::mapping::genres;

fn vocabulary(names: &[&str]) -> HashSet<String> {
	names.iter().map(|name| (*name).to_string()).collect()
}

fn scores(scored: &[(&str, f32)]) -> HashMap<String, f32> {
	scored
		.iter()
		.map(|(label, score)| ((*label).to_string(), *score))
		.collect()
}

#[test]
fn a_style_named_as_on_musicbrainz_maps_to_itself_lowercased() {
	let genres = genres(
		&scores(&[("Electronic---Vaporwave", 0.7)]),
		&vocabulary(&["vaporwave"]),
	);

	assert_eq!(genres.get("vaporwave"), Some(&0.7));
}

#[test]
fn a_style_spelled_differently_on_musicbrainz_goes_through_its_synonym() {
	let genres = genres(
		&scores(&[("Electronic---Drum n Bass", 0.5)]),
		&vocabulary(&["drum and bass"]),
	);

	assert_eq!(genres.get("drum and bass"), Some(&0.5));
}

#[test]
fn hardcore_splits_by_the_family_it_comes_from() {
	let genres = genres(
		&scores(&[("Electronic---Hardcore", 0.6), ("Rock---Hardcore", 0.3)]),
		&vocabulary(&["hardcore techno", "hardcore punk", "hardcore"]),
	);

	assert_eq!(genres.get("hardcore techno"), Some(&0.6));
	assert_eq!(genres.get("hardcore punk"), Some(&0.3));
	assert!(!genres.contains_key("hardcore"));
}

#[test]
fn a_family_is_a_genre_scored_by_its_best_style() {
	let genres = genres(
		&scores(&[("Jazz---Bop", 0.4), ("Jazz---Cool Jazz", 0.6)]),
		&vocabulary(&["jazz", "bebop"]),
	);

	assert_eq!(genres.get("jazz"), Some(&0.6));
	assert_eq!(genres.get("bebop"), Some(&0.4));
}

#[test]
fn a_family_spanning_several_genres_scores_each_of_them() {
	let genres = genres(
		&scores(&[("Funk / Soul---Neo Soul", 0.5)]),
		&vocabulary(&["funk", "soul", "neo soul"]),
	);

	assert_eq!(genres.get("funk"), Some(&0.5));
	assert_eq!(genres.get("soul"), Some(&0.5));
	assert_eq!(genres.get("neo soul"), Some(&0.5));
}

#[test]
fn styles_landing_on_the_same_genre_keep_the_highest_score() {
	let genres = genres(
		&scores(&[
			("Hip Hop---Hardcore Hip-Hop", 0.2),
			("Rock---Hardcore Hip-Hop", 0.5),
		]),
		&vocabulary(&["hardcore hip hop"]),
	);

	assert_eq!(genres.get("hardcore hip hop"), Some(&0.5));
}

#[test]
fn a_genre_musicbrainz_does_not_know_is_dropped() {
	let genres = genres(
		&scores(&[
			("Stage & Screen---Unknown Style", 0.9),
			("Not A Label", 0.9),
		]),
		&vocabulary(&["vaporwave"]),
	);

	assert_eq!(genres.len(), 0);
}
