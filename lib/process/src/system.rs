use std::io::{self, Read, Write};
use std::process::{Child, Command, ExitStatus, Output, Stdio};

use crate::call::Call;
use crate::run::Run;
use crate::running::Running;
use crate::stream::Stream;

#[derive(Clone, Copy, Debug, Default)]
pub struct System;

#[derive(Debug)]
struct Started {
	child: Child,
}

impl Run for System {
	fn output(&self, call: &Call) -> io::Result<Output> {
		command(call).output()
	}

	fn spawn(&self, call: &Call) -> io::Result<Box<dyn Running>> {
		command(call)
			.spawn()
			.map(|child| -> Box<dyn Running> { Box::new(Started { child }) })
	}

	fn status(&self, call: &Call) -> io::Result<ExitStatus> {
		command(call).status()
	}
}

impl Running for Started {
	fn kill(&mut self) -> io::Result<()> {
		self.child.kill()
	}

	fn stderr(&mut self) -> Option<Box<dyn Read + Send>> {
		self.child
			.stderr
			.take()
			.map(|pipe| -> Box<dyn Read + Send> { Box::new(pipe) })
	}

	fn stdin(&mut self) -> Option<Box<dyn Write + Send>> {
		self.child
			.stdin
			.take()
			.map(|pipe| -> Box<dyn Write + Send> { Box::new(pipe) })
	}

	fn stdout(&mut self) -> Option<Box<dyn Read + Send>> {
		self.child
			.stdout
			.take()
			.map(|pipe| -> Box<dyn Read + Send> { Box::new(pipe) })
	}

	fn wait(&mut self) -> io::Result<ExitStatus> {
		self.child.wait()
	}
}

fn stdio(stream: Stream) -> Stdio {
	match stream {
		Stream::Inherit => Stdio::inherit(),
		Stream::Null => Stdio::null(),
		Stream::Piped => Stdio::piped(),
	}
}

fn set_stream(
	command: &mut Command,
	stream: Option<Stream>,
	apply: fn(&mut Command, Stdio) -> &mut Command,
) {
	if let Some(chosen) = stream {
		let _: &mut Command = apply(command, stdio(chosen));
	}
}

fn command(call: &Call) -> Command {
	let mut command = Command::new(call.program());
	let _: &mut Command = command.args(call.argument_slice());
	for each in call.env_slice() {
		let _: &mut Command = command.env(&each.0, &each.1);
	}
	if let Some(dir) = call.dir_path() {
		let _: &mut Command = command.current_dir(dir);
	}
	set_stream(&mut command, call.stdin_stream(), Command::stdin);
	set_stream(&mut command, call.stdout_stream(), Command::stdout);
	set_stream(&mut command, call.stderr_stream(), Command::stderr);
	command
}
