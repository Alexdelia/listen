use async_std::{
	channel::{self, Receiver},
	task::block_on,
};
use listen_agent::test_support::Answer;

use crate::{
	declaration::value::Value,
	endpoint::test_support::Local,
	sync::{
		channel::Status,
		rate::{
			Pending,
			cache::{Submitted, read},
			submit::CHUNK,
			sync,
		},
		test_support::{client, source, wire},
	},
	test_support::Scratch,
};

const VALUE: Value = 70;

fn pending(local: &Local, scratch: &Scratch, count: usize) -> Pending {
	Pending {
		client: client(),
		rating: (0_u128..)
			.take(count)
			.map(|number| (source(number), VALUE))
			.collect(),
		submitted: Submitted::new(),
		cache_root: scratch.path().to_path_buf(),
		wire: wire(local),
	}
}

fn sent(rx: &Receiver<Status>) -> Vec<(String, bool)> {
	let mut sent = Vec::new();
	while let Ok(status) = rx.try_recv() {
		sent.push((format!("{:?}", status.action), status.status.is_ok()));
	}

	sent
}

fn submitted(count: usize, accepted: bool) -> (String, bool) {
	(format!("SubmitRating({count})"), accepted)
}

#[test]
fn each_chunk_is_submitted_and_reported() {
	let local = Local::in_turn(vec![Answer::new(200, b""), Answer::new(200, b"")]);
	let scratch = Scratch::new("rate_sync_chunk");
	let (tx, rx) = channel::unbounded();

	block_on(sync(
		String::from("token"),
		pending(&local, &scratch, CHUNK + 1),
		tx,
	));

	assert_eq!(sent(&rx), [submitted(CHUNK, true), submitted(1, true)]);
	assert_eq!(local.server.path_list().len(), 2);
	assert_eq!(
		read(scratch.path(), &mut Vec::new()).expect("read").len(),
		CHUNK + 1
	);
}

#[test]
fn the_cache_holds_each_accepted_chunk_and_no_refused_one() {
	let local = Local::in_turn(vec![Answer::new(200, b""), Answer::new(400, b"")]);
	let scratch = Scratch::new("rate_sync_refused");
	let (tx, rx) = channel::unbounded();

	block_on(sync(
		String::from("token"),
		pending(&local, &scratch, CHUNK + 1),
		tx,
	));

	assert_eq!(sent(&rx), [submitted(CHUNK, true), submitted(1, false)]);
	assert_eq!(
		read(scratch.path(), &mut Vec::new()).expect("read").len(),
		CHUNK
	);
}

#[test]
fn a_service_asking_to_be_left_alone_stops_the_submission() {
	let local = Local::in_turn(vec![Answer::new(429, b"").header("retry-after", "90")]);
	let scratch = Scratch::new("rate_sync_gave_up");
	let (tx, rx) = channel::unbounded();

	block_on(sync(
		String::from("token"),
		pending(&local, &scratch, CHUNK + 1),
		tx,
	));

	assert_eq!(sent(&rx), [submitted(CHUNK, false)]);
	assert_eq!(local.server.path_list().len(), 1);
	assert!(
		read(scratch.path(), &mut Vec::new())
			.expect("read")
			.is_empty()
	);
}
