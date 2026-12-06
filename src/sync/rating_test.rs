use std::collections::HashMap;

use async_std::channel;
use listen_agent::test_support::Answer;
use listen_process::test_support::Script;
use listen_prompt::test_support::typing::typing;

use crate::{
	declaration::{Source, value::Value},
	endpoint::test_support::Local,
	sync::{
		channel::Action,
		rate::{Login, Pending},
		rating::acquire_rating,
		test_support::{client, plant_refresh, source, wire},
	},
	test_support::Scratch,
	world::test_support::mute,
};

const GRANTED: &[u8] = br#"{"access_token":"A","refresh_token":"R","expires_in":3600}"#;

fn pending(local: &Local, scratch: &Scratch, rating: Vec<(Source, Value)>) -> Pending {
	Pending {
		client: client(),
		rating,
		submitted: HashMap::new(),
		cache_root: scratch.path().to_path_buf(),
		wire: wire(local),
	}
}

fn rating_list() -> Vec<(Source, Value)> {
	vec![(source(1), 50), (source(2), 70)]
}

#[test]
fn nothing_pending_is_skipped() {
	let (tx, rx) = channel::unbounded();
	let term = mute();

	let rating = acquire_rating(
		None,
		&mut Login {
			err: &mut Vec::new(),
			out: &mut Vec::new(),
			run: &Script::new(Vec::new()),
			term: &term,
		},
		&tx,
	);

	assert_eq!(rating.count, 0);
	assert!(rating.submission.is_none());
	assert_eq!(rx.len(), 0);
}

#[test]
fn an_empty_pending_is_skipped_without_a_login() {
	let local = Local::in_turn(Vec::new());
	let scratch = Scratch::new("rating_empty");
	let (tx, rx) = channel::unbounded();
	let term = mute();

	let rating = acquire_rating(
		Some(pending(&local, &scratch, Vec::new())),
		&mut Login {
			err: &mut Vec::new(),
			out: &mut Vec::new(),
			run: &Script::new(Vec::new()),
			term: &term,
		},
		&tx,
	);

	assert_eq!(rating.count, 0);
	assert!(rating.submission.is_none());
	assert_eq!(rx.len(), 0);
	assert_eq!(local.server.path_list(), Vec::<String>::new());
}

#[test]
fn a_bearer_comes_back_with_what_it_submits() {
	let local = Local::in_turn(vec![Answer::new(200, GRANTED)]);
	let scratch = Scratch::new("rating_bearer");
	plant_refresh(scratch.path());
	let (tx, rx) = channel::unbounded();
	let term = mute();

	let rating = acquire_rating(
		Some(pending(&local, &scratch, rating_list())),
		&mut Login {
			err: &mut Vec::new(),
			out: &mut Vec::new(),
			run: &Script::new(Vec::new()),
			term: &term,
		},
		&tx,
	);

	assert_eq!(rating.count, 2);
	let (bearer, submitted) = rating.submission.expect("a submission");
	assert_eq!(bearer, "A");
	assert_eq!(submitted.rating, rating_list());
	assert_eq!(rx.len(), 0);
}

#[test]
fn a_declined_login_is_skipped() {
	let local = Local::in_turn(Vec::new());
	let scratch = Scratch::new("rating_declined");
	let (tx, rx) = channel::unbounded();
	let (_keyboard, term) = typing("n").expect("the keystroke is typed");

	let rating = acquire_rating(
		Some(pending(&local, &scratch, rating_list())),
		&mut Login {
			err: &mut Vec::new(),
			out: &mut Vec::new(),
			run: &Script::new(Vec::new()),
			term: &term,
		},
		&tx,
	);

	assert_eq!(rating.count, 0);
	assert!(rating.submission.is_none());
	assert_eq!(rx.len(), 0);
}

#[test]
fn a_failed_login_is_reported_and_counted() {
	let local = Local::in_turn(Vec::new());
	let scratch = Scratch::new("rating_failed");
	let (tx, rx) = channel::unbounded();
	let term = mute();

	let rating = acquire_rating(
		Some(pending(&local, &scratch, rating_list())),
		&mut Login {
			err: &mut Vec::new(),
			out: &mut Vec::new(),
			run: &Script::new(Vec::new()),
			term: &term,
		},
		&tx,
	);

	assert_eq!(rating.count, 2);
	assert!(rating.submission.is_none());
	let status = rx.try_recv().expect("the failure is reported");
	assert!(matches!(status.action, Action::SubmitRating(0)));
	assert!(status.status.is_err());
}
