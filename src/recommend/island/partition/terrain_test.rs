use std::{collections::HashSet, path::Path};

use crate::{
	declaration::Source,
	recommend::island::{
		partition::{Island, of, terrain},
		seed::{Library, Listener, Seed},
	},
};

const NOTHING_RECORDED: &str = "/nonexistent/declarative_listen/recording";

fn library(audience: &[&[u32]], user_count: usize) -> Library {
	Library {
		seed: audience
			.iter()
			.enumerate()
			.map(|(index, listener_list)| Seed {
				mbid: Source::from_bytes([u8::try_from(index).unwrap_or_default(); 16]),
				quality: 3,
				listener: listener_list
					.iter()
					.map(|user| Listener {
						user: *user,
						weight: 1.0,
					})
					.collect(),
			})
			.collect(),
		user: (0..i64::try_from(user_count).unwrap_or_default()).collect(),
		declared: Vec::new(),
	}
}

fn two_crowds() -> Library {
	library(
		&[
			&[0, 1, 2],
			&[0, 1, 2],
			&[0, 1, 2],
			&[7, 8, 9],
			&[7, 8, 9],
			&[7, 8, 9],
		],
		10,
	)
}

fn member(island: &[Island]) -> Vec<usize> {
	let mut member: Vec<usize> = island
		.iter()
		.flat_map(|one| one.member.iter().copied())
		.collect();
	member.sort_unstable();

	member
}

#[test]
fn every_seed_lands_in_an_island_when_none_is_left_out() {
	let library = two_crowds();
	let island = of(
		&terrain(&library, Path::new(NOTHING_RECORDED)),
		1.0,
		&HashSet::new(),
	);

	assert_eq!(member(&island), vec![0, 1, 2, 3, 4, 5]);
}

#[test]
fn a_seed_left_out_lands_in_no_island() {
	let library = two_crowds();
	let island = of(
		&terrain(&library, Path::new(NOTHING_RECORDED)),
		1.0,
		&HashSet::from([3, 4, 5]),
	);

	assert_eq!(member(&island), vec![0, 1, 2]);
}

#[test]
fn a_member_left_over_still_indexes_the_whole_library() {
	let library = two_crowds();
	let island = of(
		&terrain(&library, Path::new(NOTHING_RECORDED)),
		1.0,
		&HashSet::from([0]),
	);

	assert!(member(&island).iter().all(|member| *member != 0));
	assert!(island.iter().all(|one| {
		one.member.iter().all(|member| {
			library
				.seed
				.get(*member)
				.is_some_and(|seed| seed.quality == 3)
		})
	}));
}

#[test]
fn leaving_every_seed_out_detects_no_island() {
	let library = two_crowds();
	let without = (0..library.seed.len()).collect();

	assert!(
		of(
			&terrain(&library, Path::new(NOTHING_RECORDED)),
			1.0,
			&without
		)
		.is_empty()
	);
}

fn two_full_crowds() -> Library {
	let mut listener: Vec<&[u32]> = vec![&[0, 1, 2]; 12];
	listener.extend(vec![&[7, 8, 9][..]; 12]);

	library(&listener, 10)
}

#[test]
fn two_crowds_of_twelve_make_two_islands_named_by_ordinal() {
	let library = two_full_crowds();
	let island = of(
		&terrain(&library, Path::new(NOTHING_RECORDED)),
		1.0,
		&HashSet::new(),
	);

	let found: Vec<(&str, Vec<usize>)> = island
		.iter()
		.map(|one| (one.name.as_str(), one.member.clone()))
		.collect();
	assert_eq!(
		found,
		vec![
			("island 0", (0..12).collect()),
			("island 1", (12..24).collect()),
		]
	);
}

#[test]
fn seeds_left_out_keep_the_index_every_other_seed_has_in_the_library() {
	let library = two_full_crowds();
	let island = of(
		&terrain(&library, Path::new(NOTHING_RECORDED)),
		1.0,
		&HashSet::from([0, 12]),
	);

	let found: Vec<Vec<usize>> = island.iter().map(|one| one.member.clone()).collect();
	assert_eq!(found, vec![(1..12).collect::<Vec<_>>(), (13..24).collect()]);
}

#[test]
fn crowds_too_small_to_stand_alone_merge_into_one_island() {
	let library = two_crowds();
	let island = of(
		&terrain(&library, Path::new(NOTHING_RECORDED)),
		1.0,
		&HashSet::new(),
	);

	assert_eq!(island.len(), 1);
	assert_eq!(island[0].name, "island 0");
	assert_eq!(island[0].member, vec![0, 1, 2, 3, 4, 5]);
}
