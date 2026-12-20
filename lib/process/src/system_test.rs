use std::io::{ErrorKind, Read, Write as _};
use std::path::PathBuf;
use std::{env, fs, process, thread};

use crate::call::Call;
use crate::halt::Halt;
use crate::run::Run as _;
use crate::stream::Stream;
use crate::system::System;

fn shell(script: &str) -> Call {
	Call::new("sh").argument("-c").argument(script)
}

fn read_all(pipe: Option<Box<dyn Read + Send>>) -> Vec<u8> {
	let mut bytes = Vec::new();
	let count = pipe.unwrap().read_to_end(&mut bytes).unwrap();
	assert_eq!(count, bytes.len());
	bytes
}

fn scratch_dir(name: &str) -> PathBuf {
	let dir = env::temp_dir().join(format!("listen_process_{name}_{}", process::id()));
	fs::create_dir_all(&dir).unwrap();
	dir
}

#[test]
fn output_holds_what_the_program_printed() {
	let output = System.output(&shell("printf hi; printf err >&2")).unwrap();
	assert_eq!(output.stdout, b"hi");
	assert_eq!(output.stderr, b"err");
	assert!(output.status.success());
}

#[test]
fn a_child_sees_the_variable_the_caller_set() {
	let output = System
		.output(&shell("printf %s \"$LISTEN_PROCESS_PROBE\"").env("LISTEN_PROCESS_PROBE", "seen"))
		.unwrap();
	assert_eq!(output.stdout, b"seen");
}

#[test]
fn output_applies_a_stream_the_caller_set() {
	let output = System
		.output(&shell("printf hi").stdout(Stream::Null))
		.unwrap();
	assert!(output.stdout.is_empty(), "stdout went to null");
}

#[test]
fn failing_program_reports_its_status() {
	let output = System.output(&Call::new("false")).unwrap();
	assert!(!output.status.success());
	assert!(!System.status(&Call::new("false")).unwrap().success());
}

#[test]
fn missing_program_is_an_error() {
	let call = Call::new("listen-process-no-such-program");
	assert_eq!(
		System.output(&call).unwrap_err().kind(),
		ErrorKind::NotFound
	);
	assert_eq!(
		System.status(&call).unwrap_err().kind(),
		ErrorKind::NotFound
	);
	assert_eq!(
		System.spawn(&call).map(|_| ()).unwrap_err().kind(),
		ErrorKind::NotFound
	);
}

#[test]
fn runs_in_the_given_dir() {
	let dir = scratch_dir("runs_in_the_given_dir");
	let output = System.output(&Call::new("pwd").dir(&dir)).unwrap();
	let printed = String::from_utf8(output.stdout).unwrap();
	assert_eq!(
		PathBuf::from(printed.trim()),
		fs::canonicalize(&dir).unwrap()
	);
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn quiet_status_succeeds() {
	let call = Call::new("true").stdout(Stream::Null).stderr(Stream::Null);
	assert!(System.status(&call).unwrap().success());
}

#[test]
fn inherited_status_succeeds() {
	let call = Call::new("true")
		.stdin(Stream::Null)
		.stdout(Stream::Inherit)
		.stderr(Stream::Inherit);
	assert!(System.status(&call).unwrap().success());
}

#[test]
fn fed_input_comes_back() {
	let call = Call::new("cat").stdin(Stream::Piped).stdout(Stream::Piped);
	let mut running = System.spawn(&call).unwrap();
	let mut stdin = running.stdin().unwrap();
	stdin.write_all(b"fed").unwrap();
	drop(stdin);
	assert_eq!(read_all(running.stdout()), b"fed");
	assert!(running.wait().unwrap().success());
}

#[test]
fn followed_output_streams() {
	let call = shell("printf out; printf err >&2")
		.stdout(Stream::Piped)
		.stderr(Stream::Piped);
	let mut running = System.spawn(&call).unwrap();
	assert_eq!(read_all(running.stdout()), b"out");
	assert_eq!(read_all(running.stderr()), b"err");
	assert!(running.wait().unwrap().success());
}

#[test]
fn a_pipe_is_taken_once() {
	let call = Call::new("true")
		.stdin(Stream::Piped)
		.stdout(Stream::Piped)
		.stderr(Stream::Piped);
	let mut running = System.spawn(&call).unwrap();
	assert!(running.stdin().is_some());
	assert!(running.stdin().is_none());
	assert!(running.stdout().is_some());
	assert!(running.stdout().is_none());
	assert!(running.stderr().is_some());
	assert!(running.stderr().is_none());
	assert!(running.wait().unwrap().success());
}

#[test]
fn unset_streams_are_not_piped() {
	let mut running = System.spawn(&Call::new("true")).unwrap();
	assert!(running.stdin().is_none());
	assert!(running.stdout().is_none());
	assert!(running.stderr().is_none());
	assert!(running.wait().unwrap().success());
}

#[test]
fn a_killed_child_ends_without_success() {
	let call = Call::new("cat").stdin(Stream::Piped);
	let mut running = System.spawn(&call).unwrap();
	let _stdin = running.stdin().unwrap();
	running.kill().unwrap();
	assert!(!running.wait().unwrap().success());
}

#[test]
fn a_halt_takes_the_whole_group_down() {
	let halt = Halt::default();
	let call = shell("(sleep 2; echo survived) & wait").stdout(Stream::Piped);
	let mut running = System.spawn_under(&call, &halt).unwrap();
	halt.halt();
	assert_eq!(read_all(running.stdout()), b"");
	assert!(!running.wait().unwrap().success());
}

#[test]
fn output_under_a_halt_holds_what_the_program_printed() {
	let output = System
		.output_under(&shell("printf hi"), &Halt::default())
		.unwrap();
	assert_eq!(output.stdout, b"hi");
	assert!(output.status.success());
}

#[test]
fn output_under_a_halt_already_pulled_runs_nothing() {
	let halt = Halt::default();
	halt.halt();
	assert_eq!(
		System
			.output_under(&shell("printf hi"), &halt)
			.unwrap_err()
			.kind(),
		ErrorKind::Interrupted
	);
}

#[test]
fn a_halt_pulled_mid_output_ends_it() {
	let halt = Halt::default();
	let output = thread::scope(|scope| {
		let running = scope.spawn(|| System.output_under(&shell("sleep 30"), &halt));
		while halt.entered_count() == 0 {
			thread::yield_now();
		}
		halt.halt();
		running.join().unwrap()
	});
	assert!(!output.unwrap().status.success());
}

#[test]
fn a_child_spawned_under_a_halt_is_killed_with_its_group() {
	let call = shell("(sleep 2; echo survived) & wait").stdout(Stream::Piped);
	let mut running = System.spawn_under(&call, &Halt::default()).unwrap();
	running.kill().unwrap();
	assert_eq!(read_all(running.stdout()), b"");
	assert!(!running.wait().unwrap().success());
}
