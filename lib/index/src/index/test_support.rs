use std::{fs, path::Path};

use crate::{literal::literal, test_support::clock::INDEX_BUILT_ON};

use super::{
	Meta,
	layout::{
		ARTIST_LINK, BUCKET, META, RECORDING, RECORDING_ARTIST, RECORDING_LISTENER, USER_LISTEN,
		USER_STAT, shard,
	},
};

pub(crate) const BUILT_FROM: &str = "2026-08-21 00:00:03.155180+00:00";
pub(crate) const OWN: u32 = 7;

pub(crate) fn meta() -> Meta {
	Meta {
		absorbed: 0,
		built: INDEX_BUILT_ON.to_owned(),
		dump: BUILT_FROM.to_owned(),
		gap: Vec::new(),
		own: Some(OWN),
		reached: None,
		recording: 4,
		through: None,
		user: 3,
		user_listen: 5,
	}
}

pub(crate) fn complete(dir: &Path) {
	fs::create_dir_all(dir).unwrap();
	scanned(dir, &[(OWN, 1, 3)]);

	for part in [
		RECORDING,
		RECORDING_ARTIST,
		RECORDING_LISTENER,
		USER_STAT,
		ARTIST_LINK,
	] {
		parquet(&dir.join(part));
	}

	super::meta::write(dir, &meta()).unwrap();
}

pub(crate) fn parquet(path: &Path) {
	duckdb::Connection::open_in_memory()
		.unwrap()
		.execute_batch(&format!(
			"copy (select 1 as value) to {path} (format parquet);",
			path = literal(&path.display().to_string())
		))
		.unwrap();
}

pub(crate) fn scanned(dir: &Path, listen_list: &[(u32, u32, u32)]) {
	for part in [RECORDING, RECORDING_ARTIST, META] {
		fs::write(dir.join(part), "built").unwrap();
	}

	let into = dir.join(USER_LISTEN);
	fs::create_dir_all(&into).unwrap();
	let db = duckdb::Connection::open_in_memory().unwrap();
	let row_list: Vec<String> = listen_list
		.iter()
		.map(|&(user, recording, plays)| format!("({user}, {recording}, {plays})"))
		.collect();

	for bucket in 0..BUCKET {
		let (values, filter) = if bucket == 0 && !row_list.is_empty() {
			(row_list.join(","), "")
		} else {
			("(0, 0, 0)".to_owned(), "where false")
		};

		db.execute_batch(&format!(
			"copy (select * from (values {values}) as t(user_id, recording_id, plays) {filter}) \
			to '{shard}' (format parquet);",
			shard = into.join(shard(bucket)).display()
		))
		.unwrap();
	}
}
