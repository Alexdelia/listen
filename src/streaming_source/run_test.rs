use std::{
	os::unix::process::ExitStatusExt as _,
	process::{ExitStatus, Output},
};

use listen_process::{
	Call,
	test_support::{Reply, Script},
};

use crate::streaming_source::run::run;

const URL: &str = "https://www.youtube.com/watch?v=abc";

fn replying(status: i32, stderr: &[u8]) -> Script {
	Script::new(vec![Reply::Output(Output {
		status: ExitStatus::from_raw(status),
		stdout: Vec::new(),
		stderr: stderr.to_vec(),
	})])
}

#[test]
fn a_call_that_exits_successfully_is_a_download() {
	let script = replying(0, b"");
	let call = Call::new("yt-dlp").argument("--quiet");

	run(&script, &call, URL).expect("a successful exit");

	assert_eq!(script.calls(), [call]);
}

#[test]
fn a_call_that_exits_with_a_failure_says_what_it_wrote_to_stderr() {
	let error = run(&replying(256, b"boom"), &Call::new("yt-dlp"), URL)
		.expect_err("a failing exit is an error");

	assert_eq!(error.to_string(), format!("failed to download {URL}\nboom"));
}

#[test]
fn a_program_that_cannot_run_is_reported_by_name() {
	let error = run(&Script::new(Vec::new()), &Call::new("yt-dlp"), URL)
		.expect_err("an exhausted script is an error");

	assert_eq!(error.to_string(), "failed to execute yt-dlp");
}
