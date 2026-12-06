use std::fs;

use console::strip_ansi_codes;
use serde_json::Value;

use crate::{
	declaration::Source,
	recommend::{
		feed::Feed as _,
		island::{
			score::{Backing, Candidate, Tuning},
			select::{Island, Setting, Stream, stream},
			test_support::{SHOWN_AT, clock, island_origin, mute},
		},
		log::Log,
		skip::Skip,
	},
	test_support::Scratch,
};

const CYCLE: usize = 8;

const TUNING: Tuning = Tuning {
	damp: 0.6,
	allow_known_artist: false,
	backing: Backing::Head,
};

fn every_island(each: usize) -> Vec<Vec<Candidate>> {
	(0..CYCLE)
		.map(|island| candidate(u8::try_from(island).unwrap_or_default(), each))
		.collect()
}

fn candidate(nibble: u8, count: usize) -> Vec<Candidate> {
	(0..count)
		.map(|step| {
			let mut byte = [nibble; 16];
			byte[1] = u8::try_from(step).unwrap_or_default();

			Candidate {
				mbid: Source::from_bytes(byte),
				score: 1.0,
				backer: 5,
				listener: 10,
				plays: 40,
			}
		})
		.collect()
}

fn island(count: usize) -> Vec<Island> {
	(0..count)
		.map(|step| Island {
			name: format!("isl{step}"),
			member: 10,
		})
		.collect()
}

fn setting() -> Setting {
	Setting {
		ask: false,
		granularity: 1.0,
		tuning: TUNING,
	}
}

fn quiet(candidate: Vec<Vec<Candidate>>) -> Stream {
	stream(
		island(candidate.len()),
		candidate,
		setting(),
		Log::off(),
		clock(),
		mute(),
	)
}

fn drain(stream: &mut Stream, take: usize) -> Vec<u8> {
	let mut seen = Vec::new();

	for _ in 0..take {
		match stream.next(&Skip::default()) {
			Ok(Some(recommendation)) => seen.push(recommendation.mbid.as_bytes()[0]),
			_ => break,
		}
	}

	seen
}

#[test]
fn the_stream_leaves_the_island_after_every_recommendation() {
	let mut stream = quiet(vec![candidate(1, 5), candidate(2, 5)]);

	assert_eq!(drain(&mut stream, 6), vec![1, 2, 1, 2, 1, 2]);
}

#[test]
fn no_island_comes_up_twice_in_a_row_while_another_one_still_has_candidates() {
	let mut stream = quiet(every_island(4));
	let seen = drain(&mut stream, CYCLE * 2);

	assert!(
		seen.windows(2)
			.all(|pair| matches!(pair, [left, right] if left != right)),
		"{seen:?}"
	);
}

#[test]
fn a_cycle_serves_every_island_once_in_rank_order() {
	let mut stream = quiet(every_island(4));
	let seen = drain(&mut stream, CYCLE * 2);

	assert_eq!(seen, vec![0, 1, 2, 3, 4, 5, 6, 7, 0, 1, 2, 3, 4, 5, 6, 7]);
}

#[test]
fn a_spent_cycle_starts_another_one_instead_of_ending_the_stream() {
	let mut stream = quiet(every_island(4));

	assert_eq!(drain(&mut stream, CYCLE + 1).len(), CYCLE + 1);
}

#[test]
fn an_empty_island_is_skipped_without_spending_a_turn() {
	let mut stream = quiet(vec![candidate(1, 3), Vec::new(), candidate(3, 3)]);

	assert_eq!(drain(&mut stream, 6), vec![1, 3, 1, 3, 1, 3]);
}

#[test]
fn a_drained_island_hands_its_turns_to_the_ones_left() {
	let mut stream = quiet(vec![candidate(1, 1), candidate(2, 3)]);

	assert_eq!(drain(&mut stream, 4), vec![1, 2, 2, 2]);
}

#[test]
fn a_drained_stream_stops() {
	let mut stream = quiet(vec![candidate(1, 2)]);

	assert_eq!(drain(&mut stream, 5).len(), 2);
}

#[test]
fn no_candidate_yields_nothing() {
	let mut stream = quiet(vec![Vec::new(), Vec::new()]);

	assert_eq!(drain(&mut stream, 3), Vec::<u8>::new());
}

#[test]
fn a_single_island_serves_everything_it_has() {
	let mut stream = quiet(vec![candidate(1, 7)]);

	assert_eq!(drain(&mut stream, 9).len(), 7);
}

fn declined_source() -> Source {
	let mut byte = [1; 16];
	byte[1] = 0;

	Source::from_bytes(byte)
}

#[test]
fn a_declined_candidate_is_neither_served_nor_logged() {
	let scratch = Scratch::new("select_declined");
	let log = scratch.path().join("recommended.jsonl");

	let mut stream = stream(
		island(1),
		vec![candidate(1, 2)],
		setting(),
		Log::file(log.clone()),
		clock(),
		mute(),
	);
	let mut skip = Skip::default();
	let declined = declined_source();
	assert!(skip.fresh(declined));

	let mut seen = Vec::new();
	while let Ok(Some(recommendation)) = stream.next(&skip) {
		seen.push(recommendation.mbid);
	}

	assert_eq!(seen.len(), 1);
	assert!(!seen.contains(&declined));

	let logged = fs::read_to_string(&log).unwrap_or_default();

	assert!(!logged.contains(&declined.to_string()), "{logged}");
}

#[test]
fn every_pick_is_logged_with_the_island_the_tuning_and_the_time_the_clock_gave() {
	let scratch = Scratch::new("select_logged");
	let log = scratch.path().join("recommended.jsonl");
	let mut stream = stream(
		island(1),
		vec![candidate(1, 1)],
		Setting {
			ask: false,
			granularity: 1.5,
			tuning: TUNING,
		},
		Log::file(log.clone()),
		clock(),
		mute(),
	);

	let picked = stream.next(&Skip::default()).unwrap().unwrap();

	let logged: Value = serde_json::from_str(fs::read_to_string(&log).unwrap().trim()).unwrap();

	assert_eq!(logged["mbid"], picked.mbid.to_string());
	assert_eq!(logged["island"], "isl0");
	assert_eq!(logged["member"], 10_u32);
	assert_eq!(logged["stay"], true);
	assert_eq!(logged["granularity"], 1.5_f64);
	assert_eq!(logged["allow_known_artist"], false);
	assert_eq!(logged["shown_at"], SHOWN_AT);
}

#[test]
fn a_log_that_cannot_be_written_fails_the_stream() {
	let scratch = Scratch::new("select_unwritable");
	fs::create_dir_all(scratch.path().join("recommended.jsonl")).unwrap();
	let mut stream = stream(
		island(1),
		vec![candidate(1, 1)],
		setting(),
		Log::file(scratch.path().join("recommended.jsonl")),
		clock(),
		mute(),
	);

	assert!(stream.next(&Skip::default()).is_err());
}

#[test]
fn a_pick_with_no_island_to_name_it_is_left_unnamed() {
	let mut stream = stream(
		Vec::new(),
		vec![candidate(1, 1)],
		setting(),
		Log::off(),
		clock(),
		mute(),
	);

	let picked = stream.next(&Skip::default()).unwrap().unwrap();

	let origin = island_origin(&picked.origin);

	assert_eq!(origin["name"], "");
	assert_eq!(origin["member"], 0_u32);
}

#[test]
fn the_position_counts_every_recommendation_the_stream_served() {
	let mut stream = quiet(vec![candidate(1, 2), candidate(2, 2)]);
	let mut position = Vec::new();

	while let Ok(Some(recommendation)) = stream.next(&Skip::default()) {
		position.push(recommendation.origin.position());
	}

	assert_eq!(position, vec![0, 1, 2, 3]);
}

#[test]
fn every_recommendation_carries_the_island_that_produced_it() {
	let mut stream = quiet(vec![candidate(1, 1), candidate(2, 1)]);
	let mut source = Vec::new();

	while let Ok(Some(recommendation)) = stream.next(&Skip::default()) {
		source.push(strip_ansi_codes(&recommendation.origin.source()).into_owned());
	}

	assert_eq!(source, vec!["island isl0", "island isl1"]);
}

#[test]
fn every_pick_says_whether_it_stayed_on_its_island() {
	let mut stream = quiet(vec![candidate(1, 2), candidate(2, 1)]);
	let mut stay = Vec::new();

	while let Ok(Some(recommendation)) = stream.next(&Skip::default()) {
		stay.push(
			island_origin(&recommendation.origin)["stay"]
				.as_bool()
				.unwrap(),
		);
	}

	assert_eq!(stay, vec![true, false, false]);
}
