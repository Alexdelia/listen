use std::{fs, iter, path::Path};

use crate::{Seed, dump::Listen, literal::literal};

pub(crate) const DECLARED: usize = 10;
pub(crate) const SHARED: usize = 6;
pub(crate) const OWN: u32 = 1;
pub(crate) const POOL_USER: u32 = 5;
pub(crate) const OTHER_RECORDING: usize = 25;

pub(crate) fn mbid(recording: usize) -> String {
	format!("00000000-0000-0000-0000-{recording:012x}")
}

pub(crate) fn artist(recording: usize) -> String {
	format!("11111111-0000-0000-0000-{recording:012x}")
}

pub(crate) fn seed(recording: usize, quality: usize) -> Seed {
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

pub(crate) fn listen(user: u32, recording: usize, plays: usize) -> String {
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

pub(crate) fn shard(into: &Path, row: &[String]) {
	fs::create_dir_all(into).unwrap();

	let db = duckdb::Connection::open_in_memory().unwrap();
	db.execute_batch(&format!(
		"copy (select * from (values {row}) as t(user_id, recording_mbid, artist_credit_mbids)) \
		to {into} (format parquet);",
		row = row.join(","),
		into = literal(&into.join("0.parquet").display().to_string())
	))
	.unwrap();
}

pub(crate) fn dump(dir: &Path, name: &str, row: &[String]) -> Listen {
	let into = dir.join("listen");
	shard(&into, row);

	Listen {
		dir: into,
		name: name.to_owned(),
	}
}

pub(crate) fn unpacked_in(cache: &Path, stamp: &str) {
	let root = cache.join("dump");
	let listen = whole(&root, stamp);
	fs::write(listen.dir.join("TIMESTAMP"), format!("{stamp}\n")).unwrap();
}

pub(crate) fn whole(dir: &Path, name: &str) -> Listen {
	let mut row = Vec::new();
	for recording in 0..DECLARED {
		row.push(listen(OWN, recording, 5));
	}
	for recording in DECLARED..DECLARED + OTHER_RECORDING {
		row.push(listen(OWN, recording, 3));
	}
	for user in OWN + 1..OWN + 1 + POOL_USER {
		for recording in 0..SHARED {
			row.push(listen(user, recording, 4));
		}
		for recording in DECLARED..DECLARED + OTHER_RECORDING {
			row.push(listen(user, recording, 3));
		}
	}

	dump(dir, name, &row)
}
