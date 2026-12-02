use std::{
	io::Read,
	process::{Child, Command, Stdio},
	thread,
};

use indicatif::ProgressBar;
use miette::{IntoDiagnostic, WrapErr, miette};

const READ: usize = 16 * 1024;

pub(crate) fn rsync(program: &str, arg: &[&str], bar: &ProgressBar) -> miette::Result<()> {
	let reached = bar.position();

	let mut child = Command::new(program)
		.args(arg)
		.stdout(Stdio::piped())
		.stderr(Stdio::piped())
		.spawn()
		.into_diagnostic()
		.wrap_err_with(|| format!("failed to execute {program}"))?;

	let complaint = complaint(&mut child);

	if let Some(out) = child.stdout.take() {
		follow(out, bar, reached);
	}

	let status = child
		.wait()
		.into_diagnostic()
		.wrap_err_with(|| format!("failed to wait on {program}"))?;

	let complaint = complaint.map_or_else(String::new, |read| read.join().unwrap_or_default());

	if !status.success() {
		return Err(miette!(
			help = "the transfer resumes where it stopped, run it again",
			"{program} failed\n{complaint}"
		));
	}

	Ok(())
}

pub(crate) fn complaint(child: &mut Child) -> Option<thread::JoinHandle<String>> {
	let mut err = child.stderr.take()?;

	Some(thread::spawn(move || {
		let mut said = String::new();
		let _ = err.read_to_string(&mut said);

		said.trim().to_string()
	}))
}

pub(super) fn follow(mut out: impl Read, bar: &ProgressBar, reached: u64) {
	let mut buffer = [0u8; READ];
	let mut record = Vec::new();

	while let Ok(read) = out.read(&mut buffer) {
		if read == 0 {
			return;
		}

		for byte in &buffer[..read] {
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
	let done = field.next()?.replace(',', "").parse().ok()?;

	if !field.next()?.ends_with('%') {
		return None;
	}

	Some(done)
}
