use crate::r#match::find::{
	matching::Mismatch,
	miss::{Miss, block, reason},
};

fn missed(url: &str, reason: Mismatch) -> Miss {
	Miss {
		reason,
		url: url.to_owned(),
	}
}

#[test]
fn a_miss_reason_reads_as_plain_text_inside_the_error() {
	assert_eq!(reason(Mismatch::Duration(-2)), "-2s");
	assert_eq!(reason(Mismatch::Duration(3)), "+3s");
	assert_eq!(reason(Mismatch::NoDuration), "no duration");
	assert_eq!(reason(Mismatch::Title), "title");
	assert_eq!(reason(Mismatch::NotSong(None)), "not a song");
	assert_eq!(reason(Mismatch::NotSong(Some("video".to_owned()))), "video");
}

#[test]
fn the_three_closest_misses_are_listed_one_per_line() {
	let listed = block(vec![
		missed("u-video", Mismatch::NotSong(None)),
		missed("u-title", Mismatch::Title),
		missed("u-far", Mismatch::Duration(-9)),
		missed("u-near", Mismatch::Duration(2)),
		missed("u-untimed", Mismatch::NoDuration),
	]);

	assert_eq!(listed, "\nu-near +2s\nu-far -9s\nu-untimed no duration");
}

#[test]
fn no_miss_lists_nothing() {
	assert_eq!(block(Vec::new()), "");
}
