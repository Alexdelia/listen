use std::fmt::Write as _;

pub(in crate::dump) use crate::test_support::listener_dump::{
	ARCHIVE, DIR, REACH, archive_of, compressed, lines, listed, tar_of,
};

pub(in crate::dump) const LINE: &str = r#"{"user_id":35598,"user_name":"Alexdelia","timestamp":1787362067,"track_metadata":{"track_name":"Fairy Dance","artist_name":"UNDEAD CORPORATION"}}"#;
pub(in crate::dump) const OTHER: &str = r#"{"user_id":123,"user_name":"someone","timestamp":1787362067,"track_metadata":{"track_name":"SWIM","artist_name":"BTS"}}"#;
const CUT_AT: usize = 20_000;

pub(in crate::dump) fn many() -> String {
	let mut text = String::new();

	for number in 0..50_000_u32 {
		writeln!(
			text,
			"{{\"user_id\":{number},\"user_name\":\"user{number}\"}}"
		)
		.unwrap();
	}

	text
}

pub(in crate::dump) fn cut_short(file_list: &[(&str, &str)]) -> Vec<u8> {
	archive_of(file_list)[..CUT_AT].to_vec()
}

pub(in crate::dump) fn truncated(file_list: &[(&str, &str)], kept: usize) -> Vec<u8> {
	compressed(&tar_of(file_list)[..kept])
}
