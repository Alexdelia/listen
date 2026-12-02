use crate::{
	declaration::Source,
	recommend::island::{
		cohort::Member,
		converge::{Found, Round, narrowed},
		partition::Island,
		score::Candidate,
	},
};

fn island(name: &str, member: &[usize]) -> Island {
	Island {
		name: name.to_string(),
		member: member.to_vec(),
	}
}

fn cohort(size: usize) -> Vec<Member> {
	(0..size)
		.map(|user| Member {
			user: i64::try_from(user).unwrap_or_default(),
			weight: 1.0,
			liked_seed: 1,
		})
		.collect()
}

fn candidate(count: usize) -> Vec<Candidate> {
	(0..count)
		.map(|step| Candidate {
			mbid: Source::from_bytes([u8::try_from(step).unwrap_or_default(); 16]),
			score: 1.0,
			backer: 5,
			listener: 10,
			plays: 40,
		})
		.collect()
}

fn found(served: &[usize]) -> Found {
	Found {
		island: served
			.iter()
			.enumerate()
			.map(|(step, served)| island(&format!("isl{step}"), &[step, step + *served]))
			.collect(),
		cohort: served.iter().map(|served| cohort(served + 1)).collect(),
		candidate: served.iter().map(|served| candidate(*served)).collect(),
	}
}

fn name(found: &Found) -> Vec<&str> {
	found
		.island
		.iter()
		.map(|island| island.name.as_str())
		.collect()
}

#[test]
fn an_island_with_no_candidate_is_barren() {
	assert_eq!(found(&[3, 0, 2, 0]).barren(), vec![1, 3]);
}

#[test]
fn an_island_serving_everything_leaves_nothing_barren() {
	assert_eq!(found(&[1, 2, 3]).barren(), [] as [usize; 0]);
}

#[test]
fn a_barren_island_hands_back_the_seeds_it_held() {
	let found = found(&[3, 0, 2]);

	assert_eq!(found.seed(&found.barren()), vec![1, 1]);
}

#[test]
fn an_island_with_no_candidate_is_dropped_from_the_list() {
	assert_eq!(name(&found(&[3, 0, 2, 0]).live()), vec!["isl0", "isl2"]);
}

#[test]
fn the_cohort_and_the_candidates_travel_with_the_island_they_belong_to() {
	let live = found(&[3, 0, 2, 0]).live();

	assert_eq!(
		live.cohort.iter().map(Vec::len).collect::<Vec<_>>(),
		vec![4, 3]
	);
	assert_eq!(
		live.candidate.iter().map(Vec::len).collect::<Vec<_>>(),
		vec![3, 2]
	);
}

#[test]
fn a_list_where_every_island_serves_something_is_left_alone() {
	assert_eq!(
		name(&found(&[1, 2, 3]).live()),
		vec!["isl0", "isl1", "isl2"]
	);
}

#[test]
fn a_list_where_no_island_serves_anything_comes_back_empty() {
	let live = found(&[0, 0]).live();

	assert!(live.island.is_empty());
	assert!(live.cohort.is_empty());
	assert!(live.candidate.is_empty());
}

#[test]
fn a_round_tells_how_many_candidates_each_island_found() {
	let round = Round::of(&found(&[0, 3]), None);

	let candidate: Vec<usize> = round.island.iter().map(|glance| glance.candidate).collect();

	assert_eq!(candidate, vec![0, 3]);
	assert_eq!(round.next_without, None);
}

#[test]
fn a_narrowed_run_records_one_round_and_keeps_only_islands_with_candidates() {
	let converged = narrowed(found(&[0, 3]));

	assert_eq!(converged.round.len(), 1);
	assert_eq!(converged.round[0].island.len(), 2);
	assert_eq!(converged.found.island.len(), 1);
}
