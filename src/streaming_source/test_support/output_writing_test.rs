use std::{
	env, fs,
	io::ErrorKind,
	os::unix::process::ExitStatusExt as _,
	path::PathBuf,
	process::{self, ExitStatus, Output},
};

use listen_process::{
	Call, Run as _,
	test_support::{Reply, Script, Spawned},
};

use super::output_writing::OutputWriting;

struct Landing(PathBuf);

impl Landing {
	fn new() -> Self {
		let dir = env::temp_dir().join(format!(
			"declarative_listen_output_writing_{pid}",
			pid = process::id()
		));
		drop(fs::remove_dir_all(&dir));
		fs::create_dir_all(&dir).expect("the landing dir is created");

		Self(dir)
	}
}

impl Drop for Landing {
	fn drop(&mut self) {
		drop(fs::remove_dir_all(&self.0));
	}
}

fn succeeded() -> Reply {
	Reply::Output(Output {
		status: ExitStatus::from_raw(0),
		stdout: Vec::new(),
		stderr: Vec::new(),
	})
}

#[test]
fn a_call_naming_an_output_lands_an_empty_file_there_before_its_reply() {
	let landing = Landing::new();
	let target = landing.0.join("landed.mp3");
	let output_writing = OutputWriting(Script::new(vec![succeeded()]));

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
	let output_writing = OutputWriting(Script::new(vec![succeeded()]));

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
	let landing = Landing::new();
	let target = landing.0.join("missing").join("landed.mp3");
	let output_writing = OutputWriting(Script::new(vec![succeeded()]));

	let error = output_writing
		.output(&Call::new("yt-dlp").argument_list(["--output".as_ref(), target.as_os_str()]))
		.unwrap_err();

	assert_eq!(error.kind(), ErrorKind::NotFound);
	assert_eq!(output_writing.0.calls().len(), 0);
}
