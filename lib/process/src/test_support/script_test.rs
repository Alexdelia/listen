use std::io::{self, ErrorKind, Read, Write as _};
use std::os::unix::process::ExitStatusExt as _;
use std::process::{ExitStatus, Output};

use crate::call::Call;
use crate::run::Run as _;
use crate::stream::Stream;
use crate::test_support::reply::{Reply, Spawned};
use crate::test_support::script::Script;

fn success() -> ExitStatus {
	ExitStatus::from_raw(0)
}

fn failure() -> ExitStatus {
	ExitStatus::from_raw(256)
}

fn printed(stdout: &[u8]) -> Output {
	Output {
		status: success(),
		stdout: stdout.to_vec(),
		stderr: Vec::new(),
	}
}

fn spawning(stdout: &[u8], stderr: &[u8], status: ExitStatus) -> Reply {
	Reply::Spawn(Spawned {
		stderr: stderr.to_vec(),
		status,
		stdout: stdout.to_vec(),
	})
}

fn refusal<T>(result: io::Result<T>) -> ErrorKind {
	result.err().unwrap().kind()
}

fn lone(reply: Reply) -> Script {
	Script::new(vec![reply])
}

fn read_all(pipe: Option<Box<dyn Read + Send>>) -> String {
	let mut text = String::new();
	let count = pipe.unwrap().read_to_string(&mut text).unwrap();
	assert_eq!(count, text.len());
	text
}

#[test]
fn replies_in_call_order() {
	let script = Script::new(vec![
		Reply::Output(printed(b"first")),
		Reply::Status(failure()),
		Reply::Output(printed(b"third")),
	]);
	let call = Call::new("any");
	assert_eq!(script.output(&call).unwrap().stdout, b"first");
	assert_eq!(script.status(&call).unwrap(), failure());
	assert_eq!(script.output(&call).unwrap().stdout, b"third");
}

#[test]
fn records_every_call() {
	let script = Script::new(vec![
		Reply::Output(printed(b"")),
		Reply::Status(success()),
		spawning(b"", b"", success()),
	]);
	let first = Call::new("one").argument("a");
	let second = Call::new("two").dir("/d");
	let third = Call::new("three").stdout(Stream::Piped);
	assert!(script.output(&first).unwrap().status.success());
	assert!(script.status(&second).unwrap().success());
	script.spawn(&third).map(|_| ()).unwrap();
	assert_eq!(script.calls(), vec![first, second, third]);
}

#[test]
fn runs_out_of_replies_as_an_error() {
	let script = Script::new(Vec::new());
	let call = Call::new("any");
	assert_eq!(refusal(script.output(&call)), ErrorKind::Other);
	assert_eq!(refusal(script.status(&call)), ErrorKind::Other);
	assert_eq!(refusal(script.spawn(&call)), ErrorKind::Other);
	assert_eq!(script.calls().len(), 3, "refused calls are still recorded");
}

#[test]
fn wrong_reply_kind_is_an_error() {
	let call = Call::new("any");
	let status = || Reply::Status(success());
	let output = || Reply::Output(printed(b""));
	let spawn = || spawning(b"", b"", success());
	assert_eq!(refusal(lone(status()).output(&call)), ErrorKind::Other);
	assert_eq!(refusal(lone(spawn()).output(&call)), ErrorKind::Other);
	assert_eq!(refusal(lone(output()).status(&call)), ErrorKind::Other);
	assert_eq!(refusal(lone(spawn()).status(&call)), ErrorKind::Other);
	assert_eq!(refusal(lone(output()).spawn(&call)), ErrorKind::Other);
	assert_eq!(refusal(lone(status()).spawn(&call)), ErrorKind::Other);
}

#[test]
fn spawned_child_serves_its_canned_output() {
	let script = Script::new(vec![spawning(b"out", b"err", failure())]);
	let call = Call::new("any").stdout(Stream::Piped).stderr(Stream::Piped);
	let mut running = script.spawn(&call).unwrap();
	assert_eq!(read_all(running.stdout()), "out");
	assert_eq!(read_all(running.stderr()), "err");
	assert!(running.stdout().is_none(), "a pipe is taken once");
	assert!(running.stderr().is_none(), "a pipe is taken once");
	assert_eq!(running.wait().unwrap(), failure());
}

#[test]
fn streams_the_call_did_not_pipe_are_absent() {
	let script = Script::new(vec![spawning(b"out", b"err", success())]);
	let mut running = script.spawn(&Call::new("any")).unwrap();
	assert!(running.stdin().is_none());
	assert!(running.stdout().is_none());
	assert!(running.stderr().is_none());
	assert!(script.fed().is_empty(), "no stdin pipe, nothing to feed");
}

#[test]
fn records_what_was_fed() {
	let script = Script::new(vec![
		spawning(b"", b"", success()),
		spawning(b"", b"", success()),
	]);
	let call = Call::new("any").stdin(Stream::Piped);
	let mut first = script.spawn(&call).unwrap();
	let mut stdin = first.stdin().unwrap();
	stdin.write_all(b"ab").unwrap();
	stdin.write_all(b"cd").unwrap();
	stdin.flush().unwrap();
	assert!(first.stdin().is_none(), "a pipe is taken once");
	let mut second = script.spawn(&call).unwrap();
	second.stdin().unwrap().write_all(b"ef").unwrap();
	assert_eq!(script.fed(), vec![b"abcd".to_vec(), b"ef".to_vec()]);
}

#[test]
fn records_every_kill() {
	let script = Script::new(vec![spawning(b"", b"", success())]);
	let mut running = script.spawn(&Call::new("any")).unwrap();
	assert_eq!(script.killed(), 0);
	running.kill().unwrap();
	assert_eq!(script.killed(), 1);
	assert_eq!(running.wait().unwrap(), success());
}
