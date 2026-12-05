use std::{
	fs, io,
	process::{ExitStatus, Output},
};

use listen_process::{Call, Run, Running, test_support::Script};

const OUTPUT: &str = "--output";

pub(in crate::sync) struct OutputWriting(pub Script);

impl Run for OutputWriting {
	fn output(&self, call: &Call) -> io::Result<Output> {
		landed(call)?;
		self.0.output(call)
	}

	fn spawn(&self, call: &Call) -> io::Result<Box<dyn Running>> {
		self.0.spawn(call)
	}

	fn status(&self, call: &Call) -> io::Result<ExitStatus> {
		self.0.status(call)
	}
}

fn landed(call: &Call) -> io::Result<()> {
	call.argument_slice()
		.iter()
		.skip_while(|argument| *argument != OUTPUT)
		.nth(1)
		.map_or(Ok(()), |target| fs::write(target, []))
}
