use crate::{
	args::{RecommendSort, RecommendSource},
	recommend::ensure_target::{ensure_artist, ensure_local_target, ensure_username},
};

const USERNAME_SOURCE: [RecommendSource; 4] = [
	RecommendSource::CollaborativeFiltering,
	RecommendSource::WeeklyExploration,
	RecommendSource::WeeklyExplorationLastWeek,
	RecommendSource::WeeklyExplorationCurrentWeek,
];

fn username_refusal(source: RecommendSource) -> String {
	format!(
		"{:?}",
		ensure_username(source, RecommendSort::Popularity).unwrap_err()
	)
}

#[test]
fn all_fits_every_target() {
	ensure_username(RecommendSource::All, RecommendSort::Popularity).unwrap();
	ensure_artist(RecommendSource::All).unwrap();
}

#[test]
fn a_username_source_needs_a_username() {
	for source in USERNAME_SOURCE {
		ensure_username(source, RecommendSort::Popularity).unwrap();
		assert!(ensure_artist(source).is_err());
	}
}

#[test]
fn listenbrainz_needs_an_mbid() {
	ensure_artist(RecommendSource::ListenBrainz).unwrap();
	assert!(ensure_username(RecommendSource::ListenBrainz, RecommendSort::Popularity).is_err());
}

#[test]
fn a_username_source_asked_of_an_mbid_says_it_wants_a_username() {
	let said = ensure_artist(RecommendSource::WeeklyExploration)
		.unwrap_err()
		.to_string();

	assert_eq!(
		said,
		"source weekly-exploration needs a username, not an mbid"
	);
}

#[test]
fn listenbrainz_asked_of_a_username_says_it_wants_an_mbid() {
	let said = username_refusal(RecommendSource::ListenBrainz);

	assert!(said.contains("listenbrainz"), "{said}");
	assert!(said.contains("needs an artist mbid"), "{said}");
}

#[test]
fn newest_fits_an_artist() {
	ensure_artist(RecommendSource::ListenBrainz).unwrap();
	ensure_artist(RecommendSource::All).unwrap();
}

#[test]
fn newest_asked_of_a_username_says_it_wants_an_mbid() {
	let said = format!(
		"{:?}",
		ensure_username(
			RecommendSource::CollaborativeFiltering,
			RecommendSort::Newest
		)
		.unwrap_err()
	);

	assert!(said.contains("newest"), "{said}");
	assert!(said.contains("needs an artist mbid"), "{said}");
}

#[test]
fn popularity_fits_a_username() {
	for source in USERNAME_SOURCE {
		ensure_username(source, RecommendSort::Popularity).unwrap();
	}
}

#[test]
fn island_takes_no_target() {
	ensure_local_target(RecommendSource::Island, RecommendSort::Popularity, None).unwrap();
	assert!(
		ensure_local_target(
			RecommendSource::Island,
			RecommendSort::Popularity,
			Some("alexdelia"),
		)
		.is_err()
	);
	assert!(ensure_local_target(RecommendSource::Island, RecommendSort::Newest, None).is_err());
}

#[test]
fn forecast_takes_no_target() {
	let said = format!(
		"{:?}",
		ensure_local_target(
			RecommendSource::Forecast,
			RecommendSort::Popularity,
			Some("alexdelia"),
		)
		.unwrap_err()
	);

	assert!(said.contains("forecast"), "{said}");
}

#[test]
fn a_local_source_asked_for_a_newest_order_says_it_wants_an_mbid() {
	let said = ensure_local_target(RecommendSource::Island, RecommendSort::Newest, None)
		.unwrap_err()
		.to_string();

	assert_eq!(said, "sort newest needs an artist mbid, not source island");
}
