use chrono::NaiveDate;

use crate::{
	args::RecommendSort,
	declaration::Source,
	recommend::{
		listen_count::{catalogue::Catalogue, payload::Popularity, rank::rank},
		recommendation::Recommendation,
	},
};

fn popularity(nibble: u8, listen: Option<u64>) -> Popularity {
	Popularity {
		recording_mbid: mbid(nibble),
		total_listen_count: listen,
		total_user_count: listen.and_then(|count| count.checked_div(10)),
	}
}

fn mbid(nibble: u8) -> Source {
	Source::from_bytes([nibble; 16])
}

fn date(year: i32, month: u32, day: u32) -> NaiveDate {
	NaiveDate::from_ymd_opt(year, month, day).unwrap_or_default()
}

fn catalogue(nibble: &[u8], dated: &[(u8, NaiveDate)]) -> Catalogue {
	Catalogue {
		artist: "Mili".to_owned(),
		recording: nibble.iter().map(|each| mbid(*each)).collect(),
		released: dated.iter().map(|entry| (mbid(entry.0), entry.1)).collect(),
	}
}

fn nibbles(ranked: &[Recommendation]) -> Vec<u8> {
	ranked
		.iter()
		.map(|recommendation| recommendation.mbid.as_bytes()[0])
		.collect()
}

fn by_popularity(nibble: &[u8], popularity: Vec<Popularity>) -> Vec<Recommendation> {
	rank(
		RecommendSort::Popularity,
		&catalogue(nibble, &[]),
		popularity,
	)
}

#[test]
fn the_most_listened_recording_comes_first() {
	let ranked = by_popularity(
		&[1, 2, 3],
		vec![
			popularity(1, Some(700)),
			popularity(2, Some(1200)),
			popularity(3, Some(900)),
		],
	);

	assert_eq!(nibbles(&ranked), vec![2, 3, 1]);
}

#[test]
fn a_recording_nobody_listened_to_is_dropped() {
	let ranked = by_popularity(
		&[1, 2, 3],
		vec![
			popularity(1, Some(700)),
			popularity(2, None),
			popularity(3, Some(0)),
		],
	);

	assert_eq!(nibbles(&ranked), vec![1]);
}

#[test]
fn a_recording_the_popularity_left_out_is_dropped() {
	let ranked = by_popularity(&[1, 2], vec![popularity(1, Some(700))]);

	assert_eq!(nibbles(&ranked), vec![1]);
}

#[test]
fn the_position_follows_the_ranking() {
	let ranked = by_popularity(
		&[1, 2],
		vec![popularity(1, Some(700)), popularity(2, Some(1200))],
	);

	assert_eq!(
		ranked
			.iter()
			.map(|recommendation| recommendation.origin.position())
			.collect::<Vec<_>>(),
		vec![0, 1]
	);
}

#[test]
fn the_counts_travel_with_the_recommendation() {
	let ranked = by_popularity(&[1], vec![popularity(1, Some(700))]);

	let origin = serde_json::to_value(&ranked[0].origin).unwrap();

	assert_eq!(origin["listen_count"]["listen"], 700_i32);
	assert_eq!(origin["listen_count"]["user"], 70_i32);
}

#[test]
fn the_newest_release_comes_first() {
	let ranked = rank(
		RecommendSort::Newest,
		&catalogue(
			&[1, 2, 3],
			&[
				(1, date(2019, 3, 8)),
				(2, date(2026, 1, 17)),
				(3, date(2021, 11, 4)),
			],
		),
		vec![
			popularity(1, Some(1200)),
			popularity(2, Some(700)),
			popularity(3, Some(900)),
		],
	);

	assert_eq!(nibbles(&ranked), vec![2, 3, 1]);
}

#[test]
fn a_just_released_recording_nobody_listened_to_yet_still_comes_first() {
	let ranked = rank(
		RecommendSort::Newest,
		&catalogue(&[1, 2], &[(1, date(2019, 3, 8)), (2, date(2026, 8, 3))]),
		vec![popularity(1, Some(1200)), popularity(2, None)],
	);

	assert_eq!(nibbles(&ranked), vec![2, 1]);
}

#[test]
fn a_recording_the_popularity_left_out_is_kept() {
	let ranked = rank(
		RecommendSort::Newest,
		&catalogue(&[1, 2], &[(1, date(2019, 3, 8)), (2, date(2026, 8, 3))]),
		vec![popularity(1, Some(1200))],
	);

	assert_eq!(nibbles(&ranked), vec![2, 1]);
}

#[test]
fn an_undated_recording_sits_after_every_dated_one() {
	let ranked = rank(
		RecommendSort::Newest,
		&catalogue(&[1, 2, 3], &[(3, date(1998, 6, 2))]),
		vec![
			popularity(1, Some(700)),
			popularity(2, Some(1200)),
			popularity(3, Some(900)),
		],
	);

	assert_eq!(nibbles(&ranked), vec![3, 2, 1]);
}

#[test]
fn the_release_date_travels_with_the_recommendation() {
	let ranked = rank(
		RecommendSort::Newest,
		&catalogue(&[1], &[(1, date(2019, 3, 8))]),
		vec![popularity(1, Some(700))],
	);

	let origin = serde_json::to_value(&ranked[0].origin).unwrap();

	assert_eq!(origin["listen_count"]["released"], "2019-03-08");
}
