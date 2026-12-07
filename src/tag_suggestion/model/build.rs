use std::{
	hash::{DefaultHasher, Hash as _, Hasher as _},
	io::{self, BufRead, BufReader, Read},
	path::{Path, PathBuf},
	process::ExitStatus,
};

use console::Term;
use indicatif::ProgressBar;
use listen_cache::text;
use listen_process::{Run, Running, Stream};
use miette::{IntoDiagnostic as _, WrapErr as _, miette};

use crate::{bar, draw_target::draw_target, prompt};

use super::{
	announce::announce,
	kit::Kit,
	log::Log,
	nix::{self, NIX},
};

const SOURCE: [&str; 2] = [
	include_str!("../../../maest/default.nix"),
	include_str!("../../../maest/main.py"),
];
const RUNTIME: &str = "runtime";
const STAMP: &str = "runtime.hash";
pub(super) const PROGRAM: &str = "bin/maest";

pub(super) fn ensure(dir: &Path, kit: &mut Kit<'_>) -> miette::Result<Option<PathBuf>> {
	let runtime = dir.join(RUNTIME);
	let program = runtime.join(PROGRAM);
	let stamp = dir.join(STAMP);
	let fingerprint = fingerprint();

	if program.exists() && text::read(&stamp)?.as_deref() == Some(fingerprint.as_str()) {
		return Ok(Some(program));
	}

	if !agreed(kit, &dry_run(kit.run)?)? {
		return Ok(None);
	}

	listen_cache::prepare(&runtime)?;
	build(kit.run, kit.bar, &runtime)?;

	text::write(&stamp, &fingerprint).map(|()| Some(program))
}

pub(super) fn fingerprint() -> String {
	let mut hasher = DefaultHasher::new();
	SOURCE.hash(&mut hasher);

	format!("{:016x}", hasher.finish())
}

fn agreed(kit: &mut Kit<'_>, planned: &Log) -> miette::Result<bool> {
	if planned.expected() == 0 {
		return Ok(true);
	}

	announce(kit.out, planned)?;
	prompt::confirm(kit.term, "build the tag suggestion model now", false)
}

fn dry_run(runner: &dyn Run) -> miette::Result<Log> {
	let output = runner
		.output(&nix::call(&["--dry-run", "--no-link"]))
		.into_diagnostic()
		.wrap_err_with(|| format!("failed to execute {NIX}"))?;

	let mut log = Log::default();
	String::from_utf8_lossy(&output.stderr)
		.lines()
		.for_each(|line| log.feed(line));

	if !output.status.success() {
		return Err(nix::failed("evaluate", &log));
	}

	Ok(log)
}

fn build(runner: &dyn Run, bar: &Term, runtime: &Path) -> miette::Result<()> {
	let call = nix::call(&["--out-link", &runtime.to_string_lossy()])
		.stdout(Stream::Null)
		.stderr(Stream::Piped);
	let mut child = runner
		.spawn(&call)
		.into_diagnostic()
		.wrap_err_with(|| format!("failed to execute {NIX}"))?;
	let stderr = child.stderr();

	bar::message_template("model", "cyan").map_or_else(Err, |style| {
		let progress = bar::ticking(
			ProgressBar::with_draw_target(Some(0), draw_target(bar)).with_style(style),
		);

		watched(child.as_mut(), stderr, &progress)
	})
}

pub(super) fn watched(
	child: &mut dyn Running,
	stderr: Option<Box<dyn Read + Send>>,
	progress: &ProgressBar,
) -> miette::Result<()> {
	let Some(piped) = stderr else {
		return Err(miette!("no stderr from {NIX}"));
	};
	let mut log = Log::default();

	let followed = follow(BufReader::new(piped), &mut log, progress);
	if followed.is_err() {
		drop(child.kill());
	}
	let waited = child.wait();
	progress.finish_and_clear();

	finished(followed, waited, &log)
}

pub(super) fn follow(
	stderr: impl BufRead,
	log: &mut Log,
	progress: &ProgressBar,
) -> io::Result<()> {
	for line in stderr.split(b'\n') {
		log.feed(&String::from_utf8_lossy(&line?));

		progress.set_length(log.expected());
		progress.set_position(log.done());
		progress.set_message(log.current().unwrap_or_default().to_owned());
	}

	Ok(())
}

pub(super) fn finished(
	followed: io::Result<()>,
	waited: io::Result<ExitStatus>,
	log: &Log,
) -> miette::Result<()> {
	followed
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot read {NIX} stderr"))?;
	let status = waited
		.into_diagnostic()
		.wrap_err_with(|| format!("failed to wait for {NIX}"))?;

	if !status.success() {
		return Err(nix::failed("build", log));
	}

	Ok(())
}
