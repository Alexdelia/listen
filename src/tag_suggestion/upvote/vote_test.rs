use listen_agent::test_support::Answer;
use uuid::Uuid;

use crate::{
	tag_suggestion::{
		test_support::{Booth, GRANTED, client, given},
		upvote::{outcome::Outcome, vote::vote},
	},
	world::test_support::mute,
};

#[test]
fn nothing_checked_logs_in_to_nothing_and_upvotes_nothing() {
	let booth = Booth::new("vote_unchecked", Vec::new());
	let term = mute();
	let mut out = Vec::new();
	let mut err = Vec::new();

	let cast = vote(
		&mut booth.ballot(given(), &mut out, &mut err, &term),
		&client(),
		Uuid::nil(),
		Vec::new(),
	);

	assert!(matches!(cast.outcome, Outcome::Silent));
	assert_eq!(cast.upvoted, Vec::<&str>::new());
	assert_eq!(booth.local.server.path_list(), Vec::<String>::new());
}

#[test]
fn every_checked_genre_goes_out_once_logged_in() {
	let booth = Booth::logged_in(
		"vote_checked",
		vec![Answer::new(200, GRANTED), Answer::new(200, b"")],
	);
	let term = mute();
	let mut out = Vec::new();
	let mut err = Vec::new();

	let cast = vote(
		&mut booth.ballot(given(), &mut out, &mut err, &term),
		&client(),
		Uuid::nil(),
		vec!["vaporwave"],
	);

	assert!(matches!(cast.outcome, Outcome::Silent));
	assert_eq!(cast.upvoted, ["vaporwave"]);
}
