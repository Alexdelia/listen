use crate::{
	args::POPULARITY_DAMP,
	recommend::island::{
		cohort::Member,
		index::Index,
		score::{Backing, Candidate, MIN_BACKER, MIN_DISTINCT_BACKER, Tuning, of},
		test_support::{BRUSHED, LIBRARY, LOVED, OTHER, SEED, artist, index, mbid},
	},
};

const UNKNOWN_ARTIST_ONLY: Tuning = Tuning {
	damp: POPULARITY_DAMP,
	allow_known_artist: false,
	backing: Backing::Head,
};

const REQUESTED: Tuning = Tuning {
	backing: Backing::Reach,
	..UNKNOWN_ARTIST_ONLY
};

fn cohort(member: u32) -> Vec<Vec<Member>> {
	cohort_liking(member, 1)
}

fn cohort_liking(member: u32, liked_seed: u32) -> Vec<Vec<Member>> {
	vec![
		(0..member)
			.map(|user| Member {
				user: i64::from(user),
				weight: 1.0,
				liked_seed,
			})
			.collect(),
	]
}

fn uniform(member: u32) -> Vec<(u32, u32)> {
	(0..member).map(|user| (user, LIBRARY)).collect()
}

fn every(listen: &[(u32, u32)]) -> Vec<(u32, u32, u32)> {
	(0..MIN_BACKER)
		.flat_map(|user| {
			listen
				.iter()
				.map(move |&(recording, plays)| (user, recording, plays))
		})
		.collect()
}

fn served(index: &Index, member: u32) -> Vec<Candidate> {
	served_as(index, &cohort(member), UNKNOWN_ARTIST_ONLY)
}

fn served_as(index: &Index, cohort: &[Vec<Member>], tuning: Tuning) -> Vec<Candidate> {
	of(index, cohort, tuning)
		.unwrap()
		.into_iter()
		.next()
		.unwrap_or_default()
}

fn every_served(listen: &[(u32, u32)]) -> Vec<Candidate> {
	served(&index(&every(listen), &uniform(MIN_BACKER)), MIN_BACKER)
}

fn score(candidate: &[Candidate], recording: u32) -> f32 {
	let found = candidate
		.iter()
		.find(|each| each.mbid.to_string() == mbid(recording));
	assert!(found.is_some(), "no candidate for recording {recording}");

	found.unwrap().score
}

#[test]
fn a_recording_the_whole_cohort_repeats_is_a_candidate() {
	let candidate = every_served(&[(LOVED, 100)]);

	assert_eq!(
		candidate
			.iter()
			.map(|each| each.mbid.to_string())
			.collect::<Vec<_>>(),
		vec![mbid(LOVED)]
	);
	assert_eq!(candidate.first().map(|each| each.backer), Some(5));
}

#[test]
fn a_recording_the_whole_cohort_played_once_and_dropped_is_no_candidate() {
	assert!(every_served(&[(BRUSHED, 1)]).is_empty());
}

#[test]
fn a_recording_most_of_the_cohort_tried_and_dropped_is_no_candidate() {
	let lover = 2;
	let listen: Vec<(u32, u32, u32)> = (0..MIN_BACKER)
		.map(|user| (user, LOVED, if user < lover { 100 } else { 1 }))
		.collect();

	assert!(served(&index(&listen, &uniform(MIN_BACKER)), MIN_BACKER).is_empty());
}

#[test]
fn a_declared_recording_never_comes_back_as_a_candidate() {
	assert!(
		!every_served(&[(SEED, 100), (LOVED, 100)])
			.iter()
			.any(|each| each.mbid.to_string() == mbid(SEED))
	);
}

#[test]
fn a_recording_sharing_an_artist_with_a_better_one_stays_out() {
	let index = index(&every(&[(LOVED, 100), (OTHER, 100)]), &uniform(MIN_BACKER));
	index
		.db
		.execute_batch(&format!(
			"insert into recording_artist values ({OTHER}, '{shared}');",
			shared = artist(LOVED)
		))
		.unwrap();

	let candidate = served(&index, MIN_BACKER);

	assert_eq!(
		candidate
			.iter()
			.map(|each| each.mbid.to_string())
			.collect::<Vec<_>>(),
		vec![mbid(LOVED)]
	);
}

fn by_a_declared_artist() -> Index {
	let index = index(&every(&[(OTHER, 100)]), &uniform(MIN_BACKER));
	index
		.db
		.execute_batch(&format!(
			"insert into recording_artist values ({OTHER}, '{declared}');",
			declared = artist(SEED)
		))
		.unwrap();

	index
}

#[test]
fn a_recording_by_a_declared_artist_stays_out() {
	assert!(served(&by_a_declared_artist(), MIN_BACKER).is_empty());
}

#[test]
fn a_recording_by_a_declared_artist_comes_back_when_known_artists_are_allowed() {
	let candidate = served_as(
		&by_a_declared_artist(),
		&cohort(MIN_BACKER),
		Tuning {
			allow_known_artist: true,
			..UNKNOWN_ARTIST_ONLY
		},
	);

	assert_eq!(
		candidate
			.iter()
			.map(|each| each.mbid.to_string())
			.collect::<Vec<_>>(),
		vec![mbid(OTHER)]
	);
}

fn loved_by(member: u32) -> Index {
	let listen: Vec<(u32, u32, u32)> = (0..member).map(|user| (user, LOVED, 100)).collect();

	index(&listen, &uniform(member))
}

#[test]
fn a_requested_island_lets_deep_backers_carry_what_too_few_heads_could_not() {
	let candidate = served_as(
		&loved_by(MIN_DISTINCT_BACKER),
		&cohort_liking(MIN_DISTINCT_BACKER, MIN_BACKER),
		REQUESTED,
	);

	assert_eq!(
		candidate
			.iter()
			.map(|each| (each.mbid.to_string(), each.backer))
			.collect::<Vec<_>>(),
		vec![(mbid(LOVED), MIN_DISTINCT_BACKER)]
	);
}

#[test]
fn a_requested_island_never_lets_too_few_backers_carry_a_recording() {
	let few = MIN_DISTINCT_BACKER - 1;

	assert!(served_as(&loved_by(few), &cohort_liking(few, u32::MAX), REQUESTED).is_empty());
}

#[test]
fn a_detected_island_counts_heads_however_many_liked_seeds_they_played() {
	assert!(
		served_as(
			&loved_by(MIN_DISTINCT_BACKER),
			&cohort_liking(MIN_DISTINCT_BACKER, MIN_BACKER),
			UNKNOWN_ARTIST_ONLY,
		)
		.is_empty()
	);
}

#[test]
fn backers_who_played_a_single_liked_seed_each_count_as_one_head() {
	assert!(served(&loved_by(MIN_BACKER - 1), MIN_BACKER - 1).is_empty());
	assert!(!served(&loved_by(MIN_BACKER), MIN_BACKER).is_empty());
}

#[test]
fn a_recording_more_of_the_pool_plays_scores_below_an_equally_loved_rarity() {
	let crowd = 20;
	let known: Vec<(u32, u32, u32)> = (MIN_BACKER..MIN_BACKER + crowd)
		.map(|user| (user, LOVED, 100))
		.collect();
	let listen = [every(&[(LOVED, 100), (OTHER, 100)]), known].concat();

	let candidate = served(&index(&listen, &uniform(MIN_BACKER)), MIN_BACKER);

	assert!(score(&candidate, OTHER) > score(&candidate, LOVED));
}

#[test]
fn a_listener_repeating_a_recording_forever_never_makes_it_popular() {
	let obsessed: Vec<(u32, u32, u32)> = (0..MIN_BACKER)
		.map(|user| (user, LOVED, u32::from(u16::MAX)))
		.collect();
	let listen = [obsessed, every(&[(OTHER, 100)])].concat();

	let candidate = served(&index(&listen, &uniform(MIN_BACKER)), MIN_BACKER);

	assert_eq!(
		candidate
			.iter()
			.map(|each| each.listener)
			.collect::<Vec<_>>(),
		vec![MIN_BACKER, MIN_BACKER]
	);
}

#[test]
fn a_wider_library_carries_a_lighter_vote() {
	let member = MIN_BACKER * 2;
	let narrow: Vec<(u32, u32, u32)> = (0..MIN_BACKER).map(|user| (user, LOVED, 100)).collect();
	let wide: Vec<(u32, u32, u32)> = (MIN_BACKER..member)
		.map(|user| (user, OTHER, 100))
		.collect();

	let library: Vec<(u32, u32)> = (0..member)
		.map(|user| {
			(
				user,
				if user < MIN_BACKER {
					LIBRARY
				} else {
					LIBRARY * 100
				},
			)
		})
		.collect();

	let candidate = served(&index(&[narrow, wide].concat(), &library), member);

	assert!(score(&candidate, LOVED) > score(&candidate, OTHER));
}

fn served_err(index: &Index, tuning: Tuning) -> bool {
	of(index, &cohort(MIN_BACKER), tuning).is_err()
}

fn with_recording_mbid_unreadable(index: &Index) {
	index
		.db
		.execute_batch(
			"drop table recording;
create table recording (recording_id uinteger, mbid varchar);
insert into recording values (1, 'not a uuid');",
		)
		.unwrap();
}

#[test]
fn an_index_without_the_artists_fails_scoring_when_known_artists_are_blocked() {
	let index = index(&every(&[(LOVED, 100)]), &uniform(MIN_BACKER));
	index
		.db
		.execute_batch("drop table recording_artist;")
		.unwrap();

	assert!(served_err(&index, UNKNOWN_ARTIST_ONLY));
}

#[test]
fn a_cohort_table_the_index_cannot_replace_fails_scoring() {
	let index = index(&every(&[(LOVED, 100)]), &uniform(MIN_BACKER));
	index
		.db
		.execute_batch("create temp view cohort as select 1 as island;")
		.unwrap();

	assert!(served_err(&index, UNKNOWN_ARTIST_ONLY));
}

#[test]
fn an_index_without_the_listener_counts_fails_scoring() {
	let index = index(&every(&[(LOVED, 100)]), &uniform(MIN_BACKER));
	index
		.db
		.execute_batch("drop table recording_listener;")
		.unwrap();

	assert!(served_err(&index, UNKNOWN_ARTIST_ONLY));
}

#[test]
fn a_recording_id_that_is_no_uuid_fails_the_ranking_query() {
	let index = index(&every(&[(LOVED, 100)]), &uniform(MIN_BACKER));
	with_recording_mbid_unreadable(&index);

	assert!(served_err(
		&index,
		Tuning {
			allow_known_artist: true,
			..UNKNOWN_ARTIST_ONLY
		}
	));
}
