use crate::{
	declaration::Entry,
	recommend::island::{
		index::Index,
		seed::{Heard, Seed, library, load, mean_q},
		test_support::{LIBRARY, LOVED, index, mbid, source},
	},
};

fn listened(listen: &[(u32, u32)]) -> Index {
	let row: Vec<(u32, u32, u32)> = listen
		.iter()
		.map(|&(user, plays)| (user, LOVED, plays))
		.collect();
	let stat: Vec<(u32, u32)> = listen.iter().map(|&(user, _)| (user, LIBRARY)).collect();

	index(&row, &stat)
}

fn declaration() -> Vec<Entry> {
	vec![Entry {
		playlist: Vec::new(),
		quality: 4,
		source: source(LOVED),
	}]
}

fn heard(recording: &str, user: i64) -> Heard {
	Heard {
		mbid: recording.to_owned(),
		user,
		weight: 0.5,
	}
}

fn seed(quality: u8) -> Seed {
	Seed {
		listener: Vec::new(),
		mbid: source(LOVED),
		quality,
	}
}

#[test]
fn every_listener_of_a_declared_recording_carries_its_own_attraction() {
	let library = load(&declaration(), &listened(&[(0, 100), (1, 1)])).unwrap();
	let first = library.seed.first().unwrap();

	assert_eq!(first.listener.len(), 2);
	assert!(first.listener[0].weight > 0.0);
	assert!(first.listener[1].weight < 0.0);
}

#[test]
fn a_declared_recording_nobody_listened_to_is_unsupported() {
	let library = load(&declaration(), &listened(&[])).unwrap();

	assert!(library.seed.is_empty());
	assert_eq!(library.unsupported(), 1);
}

#[test]
fn an_index_without_the_listens_cannot_load_the_library() {
	let index = listened(&[(0, 100)]);
	index.db.execute_batch("drop table user_stat;").unwrap();

	assert!(load(&declaration(), &index).is_err());
}

#[test]
fn listeners_are_numbered_in_the_order_the_index_heard_them() {
	let library = library(
		&declaration(),
		&[
			heard(&mbid(LOVED), 70),
			heard(&mbid(LOVED), 30),
			heard(&mbid(LOVED), 70),
		],
	);

	assert_eq!(library.user, vec![70, 30]);
	assert_eq!(
		library.seed[0]
			.listener
			.iter()
			.map(|listener| listener.user)
			.collect::<Vec<_>>(),
		vec![0, 0, 1]
	);
}

#[test]
fn a_listen_of_something_that_is_no_recording_id_is_ignored() {
	let library = library(
		&declaration(),
		&[heard("not a recording", 9), heard(&mbid(LOVED), 70)],
	);

	assert_eq!(library.user, vec![70]);
	assert_eq!(library.seed[0].listener.len(), 1);
}

#[test]
fn a_declared_recording_nobody_heard_stays_declared_but_has_no_seed() {
	let library = library(&declaration(), &[]);

	assert_eq!(library.declared, vec![source(LOVED)]);
	assert!(library.seed.is_empty());
	assert_eq!(library.unsupported(), 1);
}

#[test]
fn the_mean_quality_of_no_seed_is_zero() {
	assert!(mean_q([].iter()).abs() < f32::EPSILON);
}

#[test]
fn the_mean_quality_is_the_average_of_the_seeds() {
	let seed = [seed(4), seed(2)];

	assert!((mean_q(seed.iter()) - 3.0).abs() < f32::EPSILON);
}

#[test]
fn a_recording_id_that_is_no_uuid_fails_the_listen_query() {
	let index = listened(&[(0, 100)]);
	index
		.db
		.execute_batch(
			"drop table recording;
create table recording (recording_id uinteger, mbid varchar);
insert into recording values (1, 'not a uuid');",
		)
		.unwrap();

	assert!(load(&declaration(), &index).is_err());
}
