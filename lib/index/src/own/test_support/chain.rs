use std::{fmt::Write as _, fs, path::Path};

use listen_process::test_support::Reply;

use crate::{
	dump::Pending,
	test_support::reply::{printed, spawned},
};

use super::{listen::Listen, shard::plant};

const MEBI: u64 = 1 << 20;

pub(in crate::own) const WINDOW: [&str; 2] = [
	"2026-08-21 00:00:03.155180+00:00",
	"2026-08-22 00:00:02.641933+00:00",
];

fn waiting(number: u32, day: &str, time: &str) -> Pending {
	Pending {
		archive: format!("listenbrainz-spark-dump-{number}-{day}-{time}-incremental.tar"),
		name: format!("listenbrainz-dump-{number}-{day}-{time}-incremental"),
		number,
		reach: format!("{day}{time}").parse().unwrap(),
		size: MEBI,
	}
}

pub(in crate::own) fn first() -> Pending {
	waiting(2636, "20260822", "000002")
}

pub(in crate::own) fn second() -> Pending {
	waiting(2637, "20260823", "000003")
}

pub(in crate::own) fn listing(pending_list: &[&Pending]) -> Reply {
	let mut listed = String::new();

	for pending in pending_list {
		writeln!(
			listed,
			"-rw-r--r-- {size} 2026/08/22 00:00:02 {name}/{archive}",
			size = pending.size,
			name = pending.name,
			archive = pending.archive
		)
		.unwrap();
	}

	printed(&listed)
}

pub(in crate::own) fn pulled() -> Vec<Reply> {
	vec![
		spawned(0, "", ""),
		printed(""),
		printed("archive.tar: OK\n"),
	]
}

pub(in crate::own) fn planted(
	root: &Path,
	pending: &Pending,
	window: [&str; 2],
	listen_list: &[Listen],
) {
	let stage = root.with_file_name(format!("stage_{}", pending.number));
	fs::create_dir_all(&stage).unwrap();
	fs::write(stage.join("SCHEMA_SEQUENCE"), "1\n").unwrap();
	fs::write(stage.join("START_TIMESTAMP"), format!("{}\n", window[0])).unwrap();
	fs::write(stage.join("END_TIMESTAMP"), format!("{}\n", window[1])).unwrap();

	if !listen_list.is_empty() {
		plant(&stage, listen_list);
	}

	let mut builder = tar::Builder::new(fs::File::create(root.join(&pending.archive)).unwrap());
	builder
		.append_dir_all(pending.archive.trim_end_matches(".tar"), &stage)
		.unwrap();
	builder.finish().unwrap();
	fs::remove_dir_all(&stage).unwrap();

	fs::write(
		root.join(format!("{}.sha256", pending.archive)),
		"0123  archive.tar\n",
	)
	.unwrap();
}
