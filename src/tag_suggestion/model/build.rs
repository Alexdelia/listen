use std::{
	hash::{DefaultHasher, Hash as _, Hasher as _},
	io::{self, BufRead, BufReader, Read},
	path::{Path, PathBuf},
	process::ExitStatus,
};

use indicatif::ProgressBar;
use listen_cache::text;
use listen_process::{Run, Running, Stream};
use miette::{IntoDiagnostic as _, WrapErr as _, miette};

use crate::{bar, prompt, tag_suggestion::screen::Screen};

use super::{
	announce::announce,
	kit::Kit,
	log::Log,
	nix::{self, NIX},
	program::Program,
};

const SOURCE: [&str; 2] = [
	include_str!("../../../maest/default.nix"),
	include_str!("../../../maest/main.py"),
];
const RUNTIME: &str = "runtime";
const STAMP: &str = "runtime.hash";
pub(super) const PROGRAM: &str = "bin/maest";
pub(super) const DIR: &str = "maest";

pub(in crate::tag_suggestion) fn ready(
	cache_root: &Path,
	kit: &Kit<'_>,
) -> miette::Result<Program> {
	let dir = cache_root.join(DIR);
	let program = dir.join(RUNTIME).join(PROGRAM);

	if program.exists() && text::read(&dir.join(STAMP))?.as_deref() == Some(fingerprint().as_str())
	{
		return Ok(Program::Built(program));
	}

	let planned = dry_run(kit.run)?;
	if planned.expected() > 0 {
		return Ok(Program::Unbuilt(planned));
	}

	built(&dir, kit).map(Program::Built)
}

pub(in crate::tag_suggestion) fn agreed(
	cache_root: &Path,
	kit: &mut Kit<'_>,
	planned: &Log,
) -> miette::Result<Option<PathBuf>> {
	announce(kit.out, planned)?;
	if !prompt::confirm(kit.term, "build the tag suggestion model now", false)? {
		return Ok(None);
	}

	built(&cache_root.join(DIR), kit).map(Some)
}

fn built(dir: &Path, kit: &Kit<'_>) -> miette::Result<PathBuf> {
	let runtime = dir.join(RUNTIME);
	listen_cache::prepare(&runtime)?;
	build(kit.run, kit.screen, &runtime)?;

	text::write(&dir.join(STAMP), &fingerprint()).map(|()| runtime.join(PROGRAM))
}

pub(super) fn fingerprint() -> String {
	let mut hasher = DefaultHasher::new();
	SOURCE.hash(&mut hasher);

	format!("{:016x}", hasher.finish())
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

fn build(runner: &dyn Run, screen: &Screen, runtime: &Path) -> miette::Result<()> {
	let call = nix::call(&["--out-link", &runtime.to_string_lossy()])
		.stdout(Stream::Null)
		.stderr(Stream::Piped);
	let mut child = runner
		.spawn(&call)
		.into_diagnostic()
		.wrap_err_with(|| format!("failed to execute {NIX}"))?;
	let stderr = child.stderr();

	screen
		.bar(|target| {
			bar::message_template("model", "cyan").map(|style| {
				bar::ticking(ProgressBar::with_draw_target(Some(0), target).with_style(style))
			})
		})
		.map_or_else(Err, |progress| watched(child.as_mut(), stderr, &progress))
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
