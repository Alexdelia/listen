use crate::{
	args::RecommendSource,
	recommend::{
		assemble::island_only::island_only,
		feed::Report,
		mode::Mode,
		test_support::{Ground, on_index_day, plain_arg, publishing_nothing, request},
	},
	world::test_support::in_memory,
};

const TRACE: Mode = Mode::Trace { limit: 5 };

#[test]
fn an_island_source_feeds_the_islands_of_the_index_as_it_stands() {
	let ground = Ground::new("island_only_standing");
	ground.standing_index();
	let (mut world, _heard) = in_memory();
	let arg = plain_arg();

	let built = island_only(
		&mut world,
		&ground.place(),
		request(&arg, RecommendSource::Island, None),
		TRACE,
	)
	.unwrap();

	assert_eq!(built.fed.len(), 1);
	assert!(matches!(built.fed[0].report, Report::Island(_)));
	assert_eq!(built.local.unwrap().index.meta.built, "2026-08-15");
}

#[test]
fn a_walk_builds_the_index_before_feeding_its_islands() {
	let ground = Ground::new("island_only_walk");
	ground.standing_index();
	let (mut world, heard) = in_memory();
	on_index_day(&mut world);
	publishing_nothing(&mut world);
	let arg = plain_arg();

	let built = island_only(
		&mut world,
		&ground.place(),
		request(&arg, RecommendSource::Island, None),
		Mode::Interactive,
	)
	.unwrap();

	assert_eq!(built.fed.len(), 1);
	assert_eq!(heard.err.text(), "");
}

#[test]
fn an_island_source_given_a_target_is_refused_before_the_index_is_opened() {
	let ground = Ground::new("island_only_targeted");
	let (mut world, _heard) = in_memory();
	let arg = plain_arg();

	let error = island_only(
		&mut world,
		&ground.place(),
		request(&arg, RecommendSource::Island, Some("alexdelia")),
		TRACE,
	)
	.err()
	.unwrap();

	assert_eq!(
		error.to_string(),
		"source island takes no target, got alexdelia"
	);
}

#[test]
fn an_island_source_without_an_index_to_read_says_how_to_build_one() {
	let ground = Ground::new("island_only_unindexed");
	let (mut world, _heard) = in_memory();
	let arg = plain_arg();

	let error = island_only(
		&mut world,
		&ground.place(),
		request(&arg, RecommendSource::Island, None),
		TRACE,
	)
	.err()
	.unwrap();

	assert_eq!(error.to_string(), "no index ready to read as it stands");
}

#[test]
fn an_index_the_islands_cannot_be_read_from_stops_the_run() {
	let ground = Ground::new("island_only_bare");
	ground.bare_index();
	let (mut world, _heard) = in_memory();
	let arg = plain_arg();

	let result = island_only(
		&mut world,
		&ground.place(),
		request(&arg, RecommendSource::Island, None),
		TRACE,
	);

	assert!(result.is_err());
}
