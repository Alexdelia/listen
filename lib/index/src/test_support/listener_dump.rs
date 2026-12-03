use listen_process::test_support::Reply;

use crate::test_support::reply::printed;

pub(crate) const DIR: &str = "listenbrainz-dump-2637-20260823-000003-incremental";
pub(crate) const ARCHIVE: &str =
	"listenbrainz-listens-dump-2637-20260823-000003-incremental.tar.zst";
pub(crate) const REACH: u64 = 20_260_823_000_003;

pub(crate) fn lines(line_list: &[&str]) -> String {
	format!("{}\n", line_list.join("\n"))
}

pub(crate) fn tar_of(file_list: &[(&str, &str)]) -> Vec<u8> {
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

pub(crate) fn compressed(tar: &[u8]) -> Vec<u8> {
	zstd::encode_all(tar, 0).unwrap()
}

pub(crate) fn archive_of(file_list: &[(&str, &str)]) -> Vec<u8> {
	compressed(&tar_of(file_list))
}

pub(crate) fn listed(size: u64) -> Reply {
	printed(&format!(
		"drwxr-xr-x 4,096 2026/08/23 00:00:03 {DIR}\n\
		-rw-r--r-- {size} 2026/08/23 00:00:03 {DIR}/{ARCHIVE}\n"
	))
}
