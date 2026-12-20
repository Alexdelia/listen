use std::io::{self, Read, Write};
use std::os::unix::process::CommandExt as _;
use std::process::{Child, Command, ExitStatus, Output, Stdio};

use crate::call::Call;
use crate::halt::{Entered, Halt};
use crate::run::Run;
use crate::running::Running;
use crate::stream::Stream;

#[derive(Clone, Copy, Debug, Default)]
pub struct System;

#[derive(Debug)]
struct Started {
	child: Child,
	entered: Option<Entered>,
}

impl Run for System {
	fn output(&self, call: &Call) -> io::Result<Output> {
		command(call).output()
	}

	fn output_under(&self, call: &Call, halt: &Halt) -> io::Result<Output> {
		let (child, entered) = grouped(captured(call), halt)?;
		let output = child.wait_with_output();
		drop(entered);
		output
	}

	fn spawn(&self, call: &Call) -> io::Result<Box<dyn Running>> {
		command(call).spawn().map(|child| -> Box<dyn Running> {
			Box::new(Started {
				child,
				entered: None,
			})
		})
	}

	fn spawn_under(&self, call: &Call, halt: &Halt) -> io::Result<Box<dyn Running>> {
		let (child, entered) = grouped(command(call), halt)?;
		Ok(Box::new(Started {
			child,
			entered: Some(entered),
		}))
	}

	fn status(&self, call: &Call) -> io::Result<ExitStatus> {
		command(call).status()
	}
}

impl Running for Started {
	fn kill(&mut self) -> io::Result<()> {
		self.entered
			.as_ref()
			.map_or_else(|| self.child.kill(), Entered::kill)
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

fn grouped(mut command: Command, halt: &Halt) -> io::Result<(Child, Entered)> {
	let mut child = command.process_group(0).spawn()?;
	match halt.enter(child.id()) {
		Ok(entered) => Ok((child, entered)),
		Err(refused) => {
			let _gone_already: io::Result<()> = child.kill();
			let _reaped: io::Result<ExitStatus> = child.wait();
			Err(refused)
		}
	}
}

fn captured(call: &Call) -> Command {
	let mut command = command(call);
	let stdin = call.stdin_stream().unwrap_or(Stream::Null);
	let stdout = call.stdout_stream().unwrap_or(Stream::Piped);
	let stderr = call.stderr_stream().unwrap_or(Stream::Piped);
	set_stream(&mut command, Some(stdin), Command::stdin);
	set_stream(&mut command, Some(stdout), Command::stdout);
	set_stream(&mut command, Some(stderr), Command::stderr);
	command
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
