use std::{fs, ops::ControlFlow};

use async_std::task::block_on;
use listen_prompt::test_support::typing::typing;

use crate::{
	r#match::Reach,
	meta_brainz::test_support::permissive,
	recommend::{
		consider::consideration::consider,
		declined,
		test_support::{Ground, recommended},
	},
	tag_suggestion::Suggester,
	world::test_support::in_memory,
};

#[test]
fn a_recommendation_that_cannot_be_matched_then_is_not_declared_is_declined() {
	let ground = Ground::new("consideration_declined");
	let (mut world, heard) = in_memory();
	let (_keyboard, term) = typing("n\nn").expect("the keystroke is typed");

	let suggester = Suggester::wired(&world, &permissive(), false);
	let reach = Reach {
		agent: &world.agent,
		clock: &world.clock,
		endpoint: &world.endpoint,
		limiter: &permissive(),
		run: world.run.as_ref(),
		suggest: &suggester,
	};

	let flow = block_on(consider(
		&ground.place(),
		1,
		recommended(1),
		&reach,
		&mut *world.out,
		&mut *world.err,
		&term,
	))
	.unwrap();

	assert_eq!(flow, ControlFlow::Break(()));
	assert!(heard.err.text().contains("failed to fetch recording "));
	assert!(
		declined::load(ground.cache())
			.unwrap()
			.contains(&recommended(1).mbid)
	);
	assert_eq!(fs::read_to_string(ground.declaration()).unwrap(), "[]");
}
