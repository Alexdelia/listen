use std::path::{Path, PathBuf};

use crate::test_support::scratch;

use super::listen::Listen;

pub(in crate::own) fn dump(name: &str, listen_list: &[Listen]) -> PathBuf {
	let dir = scratch::of("own", name);
	plant(&dir, listen_list);

	dir
}

pub(in crate::own) fn plant(dir: &Path, listen_list: &[Listen]) {
	let row = listen_list
		.iter()
		.map(|listen| {
			format!(
				"(timestamp '{at}', {user}, '{mbid}', '{track}', '{artist}')",
				at = listen.at,
				user = listen.user,
				mbid = listen.mbid,
				track = listen.track,
				artist = listen.artist
			)
		})
		.collect::<Vec<_>>()
		.join(",");

	duckdb::Connection::open_in_memory()
		.unwrap()
		.execute_batch(&format!(
			"copy (select * from (values {row}) \
			as t(listened_at, user_id, recording_mbid, recording_name, artist_name)) \
			to '{shard}' (format parquet);",
			shard = dir.join("0.parquet").display()
		))
		.unwrap();
}
