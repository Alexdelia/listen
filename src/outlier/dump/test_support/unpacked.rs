use std::{fs, path::Path};

use super::{
	held::{DUMP, MBID},
	listener::OWN,
};

const OTHER: u32 = 8;

pub(in crate::outlier::dump) fn unpacked(cache: &Path) {
	let dir = cache.join("dump").join("listen");
	fs::create_dir_all(&dir).expect("the unpacked dump is created");
	fs::write(dir.join("TIMESTAMP"), format!("{DUMP}\n")).expect("the stamp is written");
	shard(&dir);
}

pub(in crate::outlier::dump) fn shard(dir: &Path) {
	duckdb::Connection::open_in_memory()
		.expect("an in-memory duckdb opens")
		.execute_batch(&format!(
			"copy (select * from (values \
			(timestamp '2026-07-11 20:39:04', {OTHER}::integer, '{MBID}', 'Fairy Dance', 'UNDEAD CORPORATION'), \
			(timestamp '2026-07-11 21:00:00', {OWN}::integer, '{MBID}', 'Fairy Dance', 'UNDEAD CORPORATION')) \
			as t(listened_at, user_id, recording_mbid, recording_name, artist_name)) \
			to '{shard}' (format parquet);",
			shard = dir.join("0.parquet").display()
		))
		.expect("the shard is written");
}
