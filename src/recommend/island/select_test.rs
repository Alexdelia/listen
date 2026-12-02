use console::strip_ansi_codes;

use crate::{
	declaration::Source,
	recommend::{
		feed::Feed,
		island::{
			score::{Backing, Candidate, Tuning},
			select::{Island, Stream, stream},
		},
		log::Log,
		recommendation::Origin,
		skip::Skip,
	},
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

fn quiet(candidate: Vec<Vec<Candidate>>) -> Stream {
	stream(
		island(candidate.len()),
		candidate,
		false,
		TUNING,
		1.0,
		Log::Off,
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

	assert!(seen.windows(2).all(|pair| pair[0] != pair[1]), "{seen:?}");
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

	assert_eq!(drain(&mut stream, 3), [] as [u8; 0]);
}

#[test]
fn a_single_island_serves_everything_it_has() {
	let mut stream = quiet(vec![candidate(1, 7)]);

	assert_eq!(drain(&mut stream, 9).len(), 7);
}

#[test]
fn a_declined_candidate_is_neither_served_nor_logged() {
	let log = std::env::temp_dir().join("declarative_listen_select_declined.jsonl");
	let _ = std::fs::remove_file(&log);

	let mut stream = stream(
		island(1),
		vec![candidate(1, 2)],
		false,
		TUNING,
		1.0,
		Log::File(log.clone()),
	);
	let mut skip = Skip::default();
	let declined = Source::from_bytes({
		let mut byte = [1; 16];
		byte[1] = 0;
		byte
	});
	skip.fresh(declined);

	let mut seen = Vec::new();
	while let Ok(Some(recommendation)) = stream.next(&skip) {
		seen.push(recommendation.mbid);
	}

	assert_eq!(seen.len(), 1);
	assert!(!seen.contains(&declined));

	let logged = std::fs::read_to_string(&log).unwrap_or_default();

	assert!(!logged.contains(&declined.to_string()), "{logged}");
	let _ = std::fs::remove_file(&log);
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
		if let Origin::Island { stay: stayed, .. } = recommendation.origin {
			stay.push(stayed);
		}
	}

	assert_eq!(stay, vec![true, false, false]);
}
