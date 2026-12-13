use std::{
	io::{self, Read},
	thread,
};

use indicatif::ProgressBar;
use listen_process::{Call, Run, Stream};
use miette::{IntoDiagnostic as _, WrapErr as _, miette};

const READ: usize = 16 * 1024;

pub(crate) fn rsync(
	run: &dyn Run,
	program: &str,
	arg: &[&str],
	bar: &ProgressBar,
) -> miette::Result<()> {
	let reached = bar.position();

	let call = Call::new(program)
		.argument_list(arg.iter().copied())
		.stdout(Stream::Piped)
		.stderr(Stream::Piped);
	let mut child = run
		.spawn(&call)
		.into_diagnostic()
		.wrap_err_with(|| format!("failed to execute {program}"))?;

	let reading = complaint(child.stderr());

	if let Some(out) = child.stdout() {
		follow(out, bar, reached);
	}

	let status = child
		.wait()
		.into_diagnostic()
		.wrap_err_with(|| format!("failed to wait on {program}"))?;

	let said = reading.map_or_else(String::new, |read| read.join().unwrap_or_default());

	if !status.success() {
		return Err(miette!(
			help = "the transfer resumes where it stopped, run it again",
			"{program} failed\n{said}"
		));
	}

	Ok(())
}

pub(crate) fn complaint(
	stderr: Option<Box<dyn Read + Send>>,
) -> Option<thread::JoinHandle<String>> {
	let err = stderr?;

	Some(thread::spawn(move || {
		io::read_to_string(err)
			.unwrap_or_default()
			.trim()
			.to_owned()
	}))
}

pub(super) fn follow(mut out: impl Read, bar: &ProgressBar, reached: u64) {
	let mut buffer = [0_u8; READ];
	let mut record = Vec::new();

	while let Ok(read) = out.read(&mut buffer) {
		if read == 0 {
			return;
		}

		for byte in buffer.iter().take(read) {
			if *byte == b'\r' || *byte == b'\n' {
				if let Some(done) = transferred(&String::from_utf8_lossy(&record)) {
					bar.set_position(reached.saturating_add(done));
				}
				record.clear();
			} else {
				record.push(*byte);
			}
		}
	}
}

pub(super) fn transferred(record: &str) -> Option<u64> {
	let mut field = record.split_whitespace();
	let done = size(field.next()?)?;

	if !field.next()?.ends_with('%') {
		return None;
	}

	Some(done)
}

fn size(field: &str) -> Option<u64> {
	field
		.strip_suffix('B')
		.unwrap_or(field)
		.replace(',', "")
		.parse()
		.ok()
}
