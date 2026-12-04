use std::{fs, path::Path};

use listen_index::Meta;

const BUCKET: u32 = 8;

const TYPED: [(&str, &str); 5] = [
	(
		"recording.parquet",
		"0::uinteger as recording_id, uuid '00000000-0000-0000-0000-000000000000' as mbid",
	),
	(
		"recording_artist.parquet",
		"0::uinteger as recording_id, uuid '00000000-0000-0000-0000-000000000000' as artist_mbid",
	),
	(
		"recording_listener.parquet",
		"0::uinteger as recording_id, 0::uinteger as listener, 0::ubigint as plays",
	),
	(
		"user_stat.parquet",
		"0::uinteger as user_id, 0::float as center, 0::float as low, 0::float as high, 0::uinteger as recording",
	),
	(
		"artist_link.parquet",
		"uuid '00000000-0000-0000-0000-000000000000' as artist_mbid, uuid '00000000-0000-0000-0000-000000000000' as related_mbid",
	),
];

const USER_LISTEN: &str =
	"0::uinteger as user_id, 0::uinteger as recording_id, 0::usmallint as plays";

pub(in crate::recommend) const BUILT_ON: &str = "2026-08-15";

pub(in crate::recommend) const NOON_ON_BUILT_DAY: u64 = 1_786_795_200;

pub(in crate::recommend) fn standing_index(cache: &Path) {
	write_index(cache, |columns| format!("select {columns} where false"));
}

pub(in crate::recommend) fn bare_index(cache: &Path) {
	write_index(cache, |_columns| "select 1 as value".to_owned());
}

fn write_index(cache: &Path, select: impl Fn(&str) -> String) {
	let dir = cache.join("index");
	let into = dir.join("user_listen");
	fs::create_dir_all(&into).expect("the index directory is created");
	let db = duckdb::Connection::open_in_memory().expect("an in-memory database");

	let part = TYPED
		.iter()
		.map(|&(name, columns)| (dir.join(name), columns))
		.chain((0..BUCKET).map(|bucket| (into.join(format!("{bucket}.parquet")), USER_LISTEN)));

	for (path, columns) in part {
		db.execute_batch(&format!(
			"copy ({select}) to '{path}' (format parquet);",
			select = select(columns),
			path = path.display()
		))
		.expect("a parquet part is written");
	}

	fs::write(dir.join("meta.json"), meta()).expect("the meta is written");
}

fn meta() -> String {
	serde_json::to_string(&Meta {
		absorbed: 0,
		built: BUILT_ON.to_owned(),
		dump: "2026-08-21 00:00:03.155180+00:00".to_owned(),
		gap: Vec::new(),
		own: None,
		reached: None,
		recording: 0,
		through: None,
		user: 0,
		user_listen: 0,
	})
	.expect("the meta serializes")
}
