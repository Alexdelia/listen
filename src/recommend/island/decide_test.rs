use console::Term;
use listen_prompt::test_support::typing::typing;

use crate::{
	declaration::Source,
	recommend::{
		feed::Feed as _,
		island::{
			score::{Backing, Candidate, Tuning},
			select::{Island, Setting, Stream, stream},
			test_support::{clock, island_origin},
		},
		log::Log,
		skip::Skip,
	},
};

const TUNING: Tuning = Tuning {
	allow_known_artist: false,
	backing: Backing::Head,
	damp: 0.6,
};

fn candidate(nibble: u8, count: u8) -> Vec<Candidate> {
	(0..count)
		.map(|step| {
			let mut byte = [nibble; 16];
			byte[1] = step;

			Candidate {
				backer: 5,
				listener: 10,
				mbid: Source::from_bytes(byte),
				plays: 40,
				score: 1.0,
			}
		})
		.collect()
}

fn asking(candidate: Vec<Vec<Candidate>>, term: Term) -> Stream {
	stream(
		(0..candidate.len())
			.map(|step| Island {
				member: 10,
				name: format!("isl{step}"),
			})
			.collect(),
		candidate,
		Setting {
			ask: true,
			granularity: 1.0,
			tuning: TUNING,
		},
		Log::off(),
		clock(),
		term,
	)
}

fn pick(stream: &mut Stream) -> (u8, bool) {
	let picked = stream.next(&Skip::default()).unwrap().unwrap();

	(
		picked.mbid.as_bytes()[0],
		island_origin(&picked.origin)["stay"].as_bool().unwrap(),
	)
}

#[test]
fn the_first_pick_is_never_asked_about() {
	let (_keyboard, term) = typing("").expect("the keystroke is typed");
	let mut stream = asking(vec![candidate(1, 2), candidate(2, 2)], term);

	assert_eq!(pick(&mut stream), (1, true));
}

#[test]
fn a_yes_keeps_the_stream_on_the_island() {
	let (_keyboard, term) = typing("y").expect("the keystroke is typed");
	let mut stream = asking(vec![candidate(1, 2), candidate(2, 2)], term);

	assert_eq!(pick(&mut stream), (1, true));
	assert_eq!(pick(&mut stream), (1, true));
}

#[test]
fn a_no_moves_the_stream_to_the_next_island() {
	let (_keyboard, term) = typing("n").expect("the keystroke is typed");
	let mut stream = asking(vec![candidate(1, 2), candidate(2, 2)], term);

	assert_eq!(pick(&mut stream), (1, true));
	assert_eq!(pick(&mut stream), (2, false));
}

#[test]
fn an_island_with_nothing_left_is_left_without_asking() {
	let (_keyboard, term) = typing("").expect("the keystroke is typed");
	let mut stream = asking(vec![candidate(1, 1), candidate(2, 2)], term);

	assert_eq!(pick(&mut stream), (1, true));
	assert_eq!(pick(&mut stream), (2, false));
}

#[test]
fn a_terminal_that_cannot_be_read_fails_the_stream() {
	let (keyboard, term) = typing("y").expect("the keystroke is typed");
	let mut stream = asking(vec![candidate(1, 2), candidate(2, 2)], term);
	assert_eq!(pick(&mut stream), (1, true));
	drop(keyboard);

	assert!(stream.next(&Skip::default()).is_err());
}
