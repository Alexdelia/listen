use listen_process::test_support::Reply;

use crate::test_support::reply::printed;

pub(super) const ID: u32 = 35598;
pub(super) const NAME: &str = "Alexdelia";
pub(super) const REACH: u64 = 20_260_823_000_003;
const DIR: &str = "listenbrainz-dump-2637-20260823-000003-incremental";
const ARCHIVE: &str = "listenbrainz-listens-dump-2637-20260823-000003-incremental.tar.zst";
const OPEN: &str = "dump/2026/08/23.listens";

pub(super) fn line(id: u32, name: &str) -> String {
	format!("{{\"user_id\":{id},\"user_name\":\"{name}\"}}\n")
}

pub(super) fn archive_of(listing: &str) -> Vec<u8> {
	let mut header = tar::Header::new_gnu();
	header.set_size(u64::try_from(listing.len()).unwrap());
	header.set_mode(0o644);
	header.set_cksum();

	let mut builder = tar::Builder::new(Vec::new());
	builder
		.append_data(&mut header, OPEN, listing.as_bytes())
		.unwrap();

	zstd::encode_all(builder.into_inner().unwrap().as_slice(), 0).unwrap()
}

pub(super) fn listed() -> Reply {
	printed(&format!(
		"drwxr-xr-x 4,096 2026/08/23 00:00:03 {DIR}\n\
		-rw-r--r-- 1,048,576 2026/08/23 00:00:03 {DIR}/{ARCHIVE}\n"
	))
}
