use crate::r#match::find::{matching::Mismatch, miss::reason};

#[test]
fn a_miss_reason_reads_as_plain_text_inside_the_error() {
	assert_eq!(reason(&Mismatch::Duration(-2)), "-2s");
	assert_eq!(reason(&Mismatch::Title), "title");
	assert_eq!(reason(&Mismatch::NotSong(None)), "not a song");
}
