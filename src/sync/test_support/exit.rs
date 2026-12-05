use std::{
	os::unix::process::ExitStatusExt as _,
	process::{ExitStatus, Output},
};

use listen_process::test_support::Reply;

pub(in crate::sync) fn exited(code: i32, stderr: &[u8]) -> Reply {
	Reply::Output(Output {
		status: ExitStatus::from_raw(code << 8),
		stdout: Vec::new(),
		stderr: stderr.to_vec(),
	})
}
