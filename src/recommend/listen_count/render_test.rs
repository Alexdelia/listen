use crate::{
	args::RecommendSort,
	recommend::listen_count::{Report, render::header},
};

fn report(sort: RecommendSort, recording: usize, dated: usize, ranked: usize) -> Report {
	Report {
		artist: "Mili".to_string(),
		sort,
		recording,
		dated,
		ranked,
	}
}

#[test]
fn popularity_counts_what_it_kept_out_of_the_catalogue() {
	let shown = header(&report(RecommendSort::Popularity, 20, 17, 14));

	assert!(shown.contains("Mili"), "{shown}");
	assert!(shown.contains("14 listened of 20 recording"), "{shown}");
}

#[test]
fn newest_counts_the_dated_recording_it_can_order() {
	let shown = header(&report(RecommendSort::Newest, 20, 17, 20));

	assert!(shown.contains("17 dated of 20 recording"), "{shown}");
}
