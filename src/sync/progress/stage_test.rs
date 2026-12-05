use crate::sync::progress::{
	Count,
	stage::{SHOWN, Stage},
};

#[test]
fn every_stage_is_shown_once() {
	for stage in [
		Stage::Download,
		Stage::Fetch,
		Stage::Gain,
		Stage::Metadata,
		Stage::Playlist,
		Stage::Rating,
		Stage::Remove,
	] {
		assert_eq!(SHOWN.iter().filter(|&&shown| shown == stage).count(), 1);
	}
}

#[test]
fn every_step_of_a_fetch_counts_the_recordings_fetched() {
	let count = Count {
		fetch: 4,
		..Count::default()
	};

	assert_eq!(
		[Stage::Fetch, Stage::Download, Stage::Metadata].map(|stage| stage.total(count)),
		[4, 4, 4]
	);
}

#[test]
fn every_stage_has_its_own_color() {
	let mut color_list = SHOWN.map(Stage::color).to_vec();
	color_list.sort_unstable();
	color_list.dedup();

	assert_eq!(color_list.len(), SHOWN.len());
}
