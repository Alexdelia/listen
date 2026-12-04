use std::collections::HashSet;

use chrono::{NaiveDate, Utc};

use crate::{
	declaration::Source,
	recommend::{
		recommendation::{Origin, Recommendation},
		skip::{Reason, Skip},
		stream::Stream,
		test_support::canned,
	},
};

fn week() -> NaiveDate {
	NaiveDate::from_ymd_opt(2026, 7, 12).unwrap_or_default()
}

fn mbid(nibble: u8) -> Source {
	Source::from_bytes([nibble; 16])
}

fn weekly(nibble: u8) -> Recommendation {
	Recommendation {
		mbid: mbid(nibble),
		origin: Origin::WeeklyExploration {
			week: week(),
			position: nibble.into(),
		},
	}
}

fn cf(nibble: u8) -> Recommendation {
	Recommendation {
		mbid: mbid(nibble),
		origin: Origin::CollaborativeFiltering {
			position: nibble.into(),
			score: 1.0,
			latest_listened_at: None,
		},
	}
}

fn listened_cf(nibble: u8) -> Recommendation {
	Recommendation {
		mbid: mbid(nibble),
		origin: Origin::CollaborativeFiltering {
			position: nibble.into(),
			score: 1.0,
			latest_listened_at: Some(Utc::now()),
		},
	}
}

fn drain(stream: &mut Stream, skip: &mut Skip) -> Vec<u8> {
	let mut seen = Vec::new();

	while let Ok(Some(shown)) = stream.next(skip) {
		seen.push(shown.recommendation.mbid.as_bytes()[0]);
	}

	seen
}

fn drain_index(stream: &mut Stream, skip: &mut Skip) -> Vec<usize> {
	let mut seen = Vec::new();

	while let Ok(Some(shown)) = stream.next(skip) {
		seen.push(shown.index);
	}

	seen
}

#[test]
fn the_first_feed_goes_first_then_all_alternate() {
	let mut stream = Stream::new(
		vec![
			canned(vec![weekly(1), weekly(2), weekly(3)]),
			canned(vec![cf(4), cf(5), cf(6)]),
		],
		false,
	);

	assert_eq!(
		drain(&mut stream, &mut Skip::default()),
		vec![1, 4, 2, 5, 3, 6]
	);
}

#[test]
fn three_feeds_take_turns_in_order() {
	let mut stream = Stream::new(
		vec![
			canned(vec![weekly(1), weekly(2)]),
			canned(vec![cf(3), cf(4)]),
			canned(vec![cf(5), cf(6)]),
		],
		false,
	);

	assert_eq!(
		drain(&mut stream, &mut Skip::default()),
		vec![1, 3, 5, 2, 4, 6]
	);
}

#[test]
fn a_drained_feed_leaves_the_others_alone() {
	let mut stream = Stream::new(
		vec![canned(vec![weekly(1)]), canned(vec![cf(4), cf(5)])],
		false,
	);

	assert_eq!(drain(&mut stream, &mut Skip::default()), vec![1, 4, 5]);
}

#[test]
fn a_drained_last_feed_leaves_the_first_alone() {
	let mut stream = Stream::new(
		vec![canned(vec![weekly(1), weekly(2)]), canned(vec![cf(4)])],
		false,
	);

	assert_eq!(drain(&mut stream, &mut Skip::default()), vec![1, 4, 2]);
}

#[test]
fn a_skipped_recommendation_still_spends_its_turn() {
	let mut skip = Skip::default();
	assert!(skip.fresh(mbid(4)));

	let mut stream = Stream::new(
		vec![
			canned(vec![weekly(1), weekly(2)]),
			canned(vec![cf(4), cf(5)]),
		],
		false,
	);

	assert_eq!(drain(&mut stream, &mut skip), vec![1, 2, 5]);
}

#[test]
fn the_index_counts_every_entry_the_stream_reads() {
	let mut skip = Skip::default();
	assert!(skip.fresh(mbid(4)));

	let mut stream = Stream::new(
		vec![
			canned(vec![weekly(1), weekly(2)]),
			canned(vec![cf(4), cf(5)]),
		],
		false,
	);

	assert_eq!(drain_index(&mut stream, &mut skip), vec![0, 2, 3]);
}

#[test]
fn a_recommendation_is_never_shown_twice() {
	let mut stream = Stream::new(
		vec![canned(vec![weekly(1)]), canned(vec![cf(1), cf(5)])],
		false,
	);

	assert_eq!(drain(&mut stream, &mut Skip::default()), vec![1, 5]);
}

#[test]
fn unlistened_drops_listened_collaborative_filtering_and_keeps_weekly() {
	let mut stream = Stream::new(
		vec![
			canned(vec![weekly(1), weekly(2)]),
			canned(vec![listened_cf(4), cf(5)]),
		],
		true,
	);

	assert_eq!(drain(&mut stream, &mut Skip::default()), vec![1, 2, 5]);
}

#[test]
fn a_single_feed_needs_no_alternation() {
	let mut stream = Stream::new(vec![canned(vec![cf(4), cf(5)])], false);

	assert_eq!(drain(&mut stream, &mut Skip::default()), vec![4, 5]);
}

#[test]
fn no_feed_yields_nothing() {
	let mut stream = Stream::new(Vec::new(), false);

	assert_eq!(drain(&mut stream, &mut Skip::default()), Vec::<u8>::new());
}

#[test]
fn every_shown_entry_carries_the_turn_of_its_feed() {
	let mut stream = Stream::new(
		vec![canned(vec![weekly(1), weekly(2)]), canned(vec![cf(4)])],
		false,
	);
	let mut turn = Vec::new();

	while let Ok(Some(shown)) = stream.next(&mut Skip::default()) {
		turn.push(shown.turn);
	}

	assert_eq!(turn, vec![0, 1, 0]);
}

#[test]
fn a_duplicate_is_traced_as_skipped() {
	let mut stream = Stream::new(
		vec![canned(vec![weekly(1)]), canned(vec![cf(1), cf(5)])],
		false,
	);
	assert_eq!(drain(&mut stream, &mut Skip::default()), vec![1, 5]);

	let skipped: Vec<(usize, usize, Reason)> = stream
		.skipped()
		.iter()
		.map(|skipped| (skipped.index, skipped.turn, skipped.reason))
		.collect();

	assert_eq!(skipped, vec![(1, 1, Reason::Duplicate)]);
}

#[test]
fn a_declared_entry_is_traced_as_declared() {
	let mut skip = Skip::new(HashSet::from([mbid(4)]), HashSet::new());
	let mut stream = Stream::new(vec![canned(vec![cf(4), cf(5)])], false);
	assert_eq!(drain(&mut stream, &mut skip), vec![5]);

	assert_eq!(
		stream
			.skipped()
			.first()
			.map(|skipped| (skipped.mbid, skipped.reason)),
		Some((mbid(4), Reason::Declared))
	);
}

#[test]
fn a_listened_entry_is_traced_as_listened_when_unlistened() {
	let mut stream = Stream::new(vec![canned(vec![listened_cf(4), cf(5)])], true);
	assert_eq!(drain(&mut stream, &mut Skip::default()), vec![5]);

	assert_eq!(
		stream.skipped().first().map(|skipped| skipped.reason),
		Some(Reason::Listened)
	);
}
