use crate::recommend::island::{
	score_row::{Ranked, collected},
	test_support::{LOVED, mbid, source},
};

fn ranked(island: i64, recording: &str) -> Ranked {
	Ranked {
		backer: 5,
		island,
		listener: 10,
		mbid: recording.to_owned(),
		plays: 40,
		score: 1.5,
	}
}

#[test]
fn every_island_gets_a_list_even_when_it_found_nothing() {
	let candidate = collected(Vec::new(), 3);

	assert_eq!(
		candidate.iter().map(Vec::len).collect::<Vec<_>>(),
		[0, 0, 0]
	);
}

#[test]
fn a_ranked_row_joins_the_island_it_names() {
	let candidate = collected(vec![ranked(1, &mbid(LOVED))], 2);

	assert_eq!(candidate.iter().map(Vec::len).collect::<Vec<_>>(), [0, 1]);
	let first = candidate[1].first().unwrap();
	assert_eq!(first.mbid, source(LOVED));
	assert_eq!((first.backer, first.listener, first.plays), (5, 10, 40));
	assert!((first.score - 1.5).abs() < f32::EPSILON);
}

#[test]
fn a_row_whose_recording_is_no_uuid_is_dropped() {
	let candidate = collected(vec![ranked(0, "not a recording")], 1);

	assert!(candidate[0].is_empty());
}

#[test]
fn a_row_naming_an_island_that_does_not_exist_is_dropped() {
	let candidate = collected(vec![ranked(5, &mbid(LOVED)), ranked(-1, &mbid(LOVED))], 2);

	assert!(candidate.iter().all(Vec::is_empty));
}

#[test]
fn a_count_beyond_what_the_candidate_holds_saturates() {
	let row = Ranked {
		backer: i64::MAX,
		listener: i64::MAX,
		plays: -1,
		..ranked(0, &mbid(LOVED))
	};

	let candidate = collected(vec![row], 1);
	let first = candidate[0].first().unwrap();

	assert_eq!(
		(first.backer, first.listener, first.plays),
		(u32::MAX, u32::MAX, u64::MAX)
	);
}
