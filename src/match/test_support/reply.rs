use std::{
	os::unix::process::ExitStatusExt as _,
	process::{ExitStatus, Output},
};

use listen_process::test_support::Reply;

pub(in crate::r#match) const SONG_LINE: &str = "Bad Apple!!\tAteam\t239\tsong\tNA\n";

pub(in crate::r#match) fn printed(stdout: &str) -> Reply {
	replied(0, stdout, "")
}

pub(in crate::r#match) fn failed(stderr: &str) -> Reply {
	replied(256, "", stderr)
}

pub(in crate::r#match) fn ran() -> Reply {
	Reply::Status(ExitStatus::from_raw(0))
}

fn replied(status: i32, stdout: &str, stderr: &str) -> Reply {
	Reply::Output(Output {
		status: ExitStatus::from_raw(status),
		stdout: stdout.as_bytes().to_vec(),
		stderr: stderr.as_bytes().to_vec(),
	})
}
