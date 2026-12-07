use std::{
	os::unix::process::ExitStatusExt as _,
	process::{ExitStatus, Output},
};

use listen_process::test_support::{Reply, Spawned};

pub(in crate::tag_suggestion) fn exited(code: i32, stdout: &[u8], stderr: &[u8]) -> Reply {
	Reply::Output(Output {
		status: ExitStatus::from_raw(code << 8),
		stdout: stdout.to_vec(),
		stderr: stderr.to_vec(),
	})
}

pub(in crate::tag_suggestion) fn spawned(code: i32, stderr: &[u8]) -> Reply {
	Reply::Spawn(Spawned {
		status: ExitStatus::from_raw(code << 8),
		stderr: stderr.to_vec(),
		stdout: Vec::new(),
	})
}
