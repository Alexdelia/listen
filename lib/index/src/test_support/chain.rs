use std::{fmt::Write as _, fs, path::Path};

use listen_process::test_support::Reply;

use crate::{
	dump::Pending,
	test_support::{
		archive::{checksummed, packed},
		reply::printed,
	},
};

const MEBI: u64 = 1 << 20;

pub(crate) const WINDOW: [&str; 2] = [
	"2026-08-21 00:00:03.155180+00:00",
	"2026-08-22 00:00:02.641933+00:00",
];

pub(crate) fn waiting(number: u32, day: &str, time: &str) -> Pending {
	Pending {
		archive: format!("listenbrainz-spark-dump-{number}-{day}-{time}-incremental.tar"),
		name: format!("listenbrainz-dump-{number}-{day}-{time}-incremental"),
		number,
		reach: format!("{day}{time}").parse().unwrap(),
		size: MEBI,
	}
}

pub(crate) fn first() -> Pending {
	waiting(2636, "20260822", "000002")
}

pub(crate) fn second() -> Pending {
	waiting(2637, "20260823", "000003")
}

pub(crate) fn listing(pending_list: &[&Pending]) -> Reply {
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

pub(crate) fn staged(root: &Path, pending: &Pending, window: [&str; 2], plant: &dyn Fn(&Path)) {
	let stage = root.with_file_name(format!("stage_{}", pending.number));
	fs::create_dir_all(&stage).unwrap();
	fs::write(stage.join("SCHEMA_SEQUENCE"), "1\n").unwrap();
	fs::write(stage.join("START_TIMESTAMP"), format!("{}\n", window[0])).unwrap();
	fs::write(stage.join("END_TIMESTAMP"), format!("{}\n", window[1])).unwrap();

	plant(&stage);

	packed(
		root,
		&pending.archive,
		pending.archive.trim_end_matches(".tar"),
		&stage,
	);
	fs::remove_dir_all(&stage).unwrap();

	checksummed(root, &pending.archive);
}
