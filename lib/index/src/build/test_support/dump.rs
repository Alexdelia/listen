use std::{fs, iter, path::Path};

use crate::{Seed, dump::Listen};

pub(in crate::build) const DECLARED: usize = 10;
pub(super) const SHARED: usize = 6;
pub(in crate::build) const OWN: u32 = 1;
pub(in crate::build) const POOL_USER: u32 = 5;
pub(in crate::build) const OTHER_RECORDING: usize = 25;
pub(crate) const DUMP: &str = "20260712-000004";

pub(super) fn mbid(recording: usize) -> String {
	format!("00000000-0000-0000-0000-{recording:012x}")
}

pub(super) fn artist(recording: usize) -> String {
	format!("11111111-0000-0000-0000-{recording:012x}")
}

pub(in crate::build) fn seed(recording: usize, quality: usize) -> Seed {
	Seed {
		mbid: mbid(recording).parse().unwrap(),
		quality: u8::try_from(quality).unwrap(),
	}
}

pub(crate) fn declaration() -> Vec<Seed> {
	(0..DECLARED)
		.map(|recording| seed(recording, recording % 5))
		.collect()
}

pub(super) fn listen(user: u32, recording: usize, plays: usize) -> String {
	iter::repeat_n(
		format!(
			"({user}, '{mbid}', ['{artist}'])",
			mbid = mbid(recording),
			artist = artist(recording)
		),
		plays,
	)
	.collect::<Vec<_>>()
	.join(",")
}

pub(super) fn dump(dir: &Path, name: &str, row: &[String]) -> Listen {
	let into = dir.join("listen");
	fs::create_dir_all(&into).unwrap();

	let db = duckdb::Connection::open_in_memory().unwrap();
	db.execute_batch(&format!(
		"copy (select * from (values {row}) as t(user_id, recording_mbid, artist_credit_mbids)) \
		to '{into}/0.parquet' (format parquet);",
		row = row.join(","),
		into = into.display()
	))
	.unwrap();

	Listen {
		dir: into,
		name: name.to_owned(),
	}
}
