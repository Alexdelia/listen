use std::fmt::Write as _;

use listen_process::test_support::Reply;

use crate::test_support::reply::printed;

pub(in crate::dump) const LINE: &str = r#"{"user_id":35598,"user_name":"Alexdelia","timestamp":1787362067,"track_metadata":{"track_name":"Fairy Dance","artist_name":"UNDEAD CORPORATION"}}"#;
pub(in crate::dump) const OTHER: &str = r#"{"user_id":123,"user_name":"someone","timestamp":1787362067,"track_metadata":{"track_name":"SWIM","artist_name":"BTS"}}"#;
pub(in crate::dump) const DIR: &str = "listenbrainz-dump-2637-20260823-000003-incremental";
pub(in crate::dump) const ARCHIVE: &str =
	"listenbrainz-listens-dump-2637-20260823-000003-incremental.tar.zst";
pub(in crate::dump) const REACH: u64 = 20_260_823_000_003;
const CUT_AT: usize = 20_000;

pub(in crate::dump) fn lines(line_list: &[&str]) -> String {
	format!("{}\n", line_list.join("\n"))
}

pub(in crate::dump) fn tar_of(file_list: &[(&str, &str)]) -> Vec<u8> {
	let mut builder = tar::Builder::new(Vec::new());

	for &(name, content) in file_list {
		let mut header = tar::Header::new_gnu();
		header.set_size(u64::try_from(content.len()).unwrap());
		header.set_mode(0o644);
		header.set_cksum();
		builder
			.append_data(&mut header, name, content.as_bytes())
			.unwrap();
	}

	builder.into_inner().unwrap()
}

pub(in crate::dump) fn compressed(tar: &[u8]) -> Vec<u8> {
	zstd::encode_all(tar, 0).unwrap()
}

pub(in crate::dump) fn archive_of(file_list: &[(&str, &str)]) -> Vec<u8> {
	compressed(&tar_of(file_list))
}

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

pub(in crate::dump) fn listed(size: u64) -> Reply {
	printed(&format!(
		"drwxr-xr-x 4,096 2026/08/23 00:00:03 {DIR}\n\
		-rw-r--r-- {size} 2026/08/23 00:00:03 {DIR}/{ARCHIVE}\n"
	))
}
