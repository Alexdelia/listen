use std::{
	fs,
	io::Write as _,
	os::unix::process::ExitStatusExt as _,
	path::Path,
	process::{ExitStatus, Output},
};

use listen_process::test_support::Reply;

use super::{held::LATEST, unpacked::shard};

const NAME: &str = "listenbrainz-dump-2636-20260822-000002-incremental";
const STEM: &str = "listenbrainz-spark-dump-2636-20260822-000002-incremental";
const SIZE: u64 = 1 << 20;

pub(in crate::outlier::dump) fn published(cache: &Path, start: &str) -> Vec<Reply> {
	let stage = cache.join("stage");
	fs::create_dir_all(&stage).expect("the stage is created");
	for (marker, content) in [
		("SCHEMA_SEQUENCE", "1"),
		("START_TIMESTAMP", start),
		("END_TIMESTAMP", LATEST),
	] {
		fs::write(stage.join(marker), format!("{content}\n")).expect("the marker is written");
	}
	shard(&stage);
	packed(&cache.join("dump"), &stage);

	vec![listed(), succeeded()]
}

fn packed(root: &Path, stage: &Path) {
	fs::create_dir_all(root).expect("the dump root is created");
	let mut builder = tar::Builder::new(
		fs::File::create(root.join(format!("{STEM}.tar"))).expect("the archive is created"),
	);
	builder
		.append_dir_all(STEM, stage)
		.expect("the stage is packed");
	builder.finish().expect("the archive is closed");
	fs::remove_dir_all(stage).expect("the stage is removed");
	pad(&root.join(format!("{STEM}.tar")));
}

fn pad(archive: &Path) {
	let held = fs::metadata(archive).expect("the archive is there").len();
	let zeros = vec![0_u8; usize::try_from(SIZE.saturating_sub(held)).expect("a length")];
	let mut file = fs::OpenOptions::new()
		.append(true)
		.open(archive)
		.expect("the archive is opened");

	file.write_all(&zeros).expect("the archive is padded");
}

fn listed() -> Reply {
	Reply::Output(Output {
		status: ExitStatus::from_raw(0),
		stderr: Vec::new(),
		stdout: format!("-rw-r--r-- {SIZE} 2026/08/22 00:00:02 {NAME}/{STEM}.tar\n").into_bytes(),
	})
}

fn succeeded() -> Reply {
	Reply::Output(Output {
		status: ExitStatus::from_raw(0),
		stderr: Vec::new(),
		stdout: Vec::new(),
	})
}
