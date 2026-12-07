use std::{
	os::unix::process::ExitStatusExt as _,
	process::{ExitStatus, Output},
};

use listen_process::test_support::{Reply, Spawned};

fn exit(code: i32) -> ExitStatus {
	ExitStatus::from_raw(code << 8)
}

pub(crate) fn printed(stdout: &str) -> Reply {
	Reply::Output(Output {
		status: exit(0),
		stderr: Vec::new(),
		stdout: stdout.as_bytes().to_vec(),
	})
}

pub(crate) fn failed(code: i32, stderr: &str) -> Reply {
	Reply::Output(Output {
		status: exit(code),
		stderr: stderr.as_bytes().to_vec(),
		stdout: Vec::new(),
	})
}

pub(crate) fn spawned(code: i32, stdout: &str, stderr: &str) -> Reply {
	Reply::Spawn(Spawned {
		status: exit(code),
		stderr: stderr.as_bytes().to_vec(),
		stdout: stdout.as_bytes().to_vec(),
	})
}
