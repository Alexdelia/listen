use std::{
	os::unix::process::ExitStatusExt as _,
	process::{ExitStatus, Output},
	sync::Arc,
	time::{Duration, SystemTime},
};

use listen_clock::test_support::Manual;
use listen_process::test_support::{Reply, Script};

use super::disk_index::NOON_ON_BUILT_DAY;
use crate::world::World;

pub(in crate::recommend) fn on_index_day(world: &mut World) {
	world.clock = Arc::new(Manual::at(
		SystemTime::UNIX_EPOCH
			.checked_add(Duration::from_secs(NOON_ON_BUILT_DAY))
			.expect("noon on the index day is representable"),
	));
}

pub(in crate::recommend) fn publishing_nothing(world: &mut World) {
	world.run = Arc::new(Script::new(vec![Reply::Output(Output {
		status: ExitStatus::from_raw(0),
		stderr: Vec::new(),
		stdout: Vec::new(),
	})]));
}
