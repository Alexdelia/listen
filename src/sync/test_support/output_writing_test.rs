use std::{fs, io::ErrorKind, os::unix::process::ExitStatusExt as _, process::ExitStatus};

use listen_process::{
	Call, Run as _,
	test_support::{Reply, Script, Spawned},
};

use super::{exited, output_writing::OutputWriting};
use crate::sync::test_support::Scratch;

#[test]
fn a_call_naming_an_output_lands_an_empty_file_there_before_its_reply() {
	let scratch = Scratch::new("landing_output");
	let target = scratch.path().join("landed.mp3");
	let output_writing = OutputWriting(Script::new(vec![exited(0, b"")]));

	let output = output_writing
		.output(&Call::new("yt-dlp").argument_list([
			"--output".as_ref(),
			target.as_os_str(),
			"url".as_ref(),
		]))
		.unwrap();

	assert!(output.status.success());
	assert_eq!(fs::read(&target).unwrap(), Vec::<u8>::new());
}

#[test]
fn a_call_naming_no_output_lands_nothing() {
	let output_writing = OutputWriting(Script::new(vec![exited(0, b"")]));

	let output = output_writing
		.output(&Call::new("rsgain").argument("--version"))
		.unwrap();

	assert!(output.status.success());
	assert_eq!(output_writing.0.calls().len(), 1);
}

#[test]
fn a_status_call_is_answered_by_the_script() {
	let output_writing = OutputWriting(Script::new(vec![Reply::Status(ExitStatus::from_raw(0))]));

	assert!(output_writing.status(&Call::new("true")).unwrap().success());
}

#[test]
fn a_spawn_call_is_answered_by_the_script() {
	let output_writing = OutputWriting(Script::new(vec![Reply::Spawn(Spawned {
		status: ExitStatus::from_raw(0),
		stderr: Vec::new(),
		stdout: Vec::new(),
	})]));

	assert!(
		output_writing
			.spawn(&Call::new("true"))
			.unwrap()
			.wait()
			.unwrap()
			.success()
	);
}

#[test]
fn an_output_that_cannot_land_fails_the_call_before_the_script_answers() {
	let output_writing = OutputWriting(Script::new(vec![exited(0, b"")]));

	let error = output_writing
		.output(
			&Call::new("yt-dlp")
				.argument_list(["--output", "/nonexistent/declarative_listen/landed.mp3"]),
		)
		.unwrap_err();

	assert_eq!(error.kind(), ErrorKind::NotFound);
	assert_eq!(output_writing.0.calls().len(), 0);
}
