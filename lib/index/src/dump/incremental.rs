use std::{
	fs,
	path::{Path, PathBuf},
};

use indicatif::ProgressBar;
use listen_process::System;
use listen_terminal::Complaint;
use miette::{IntoDiagnostic, WrapErr, miette};

use super::{super::keep, listen, rsync, space, stamp};

const MODULE: &str = "listenbrainz/incremental";
pub(super) const SUFFIX: &str = "-incremental";
pub(super) const ARCHIVE: &str = "listenbrainz-spark-dump-";
pub(super) const EXT: &str = ".tar";
const UNPACKED: &str = "incremental";
pub(super) const START: &str = "START_TIMESTAMP";
pub(super) const END: &str = "END_TIMESTAMP";
pub(super) const SEQUENCE: &str = "SCHEMA_SEQUENCE";
const SEQUENCE_UNDERSTOOD: &str = "1";

pub(crate) struct Pending {
	pub name: String,
	pub archive: String,
	pub number: u32,
	pub size: u64,
	pub reach: u64,
}

pub(crate) struct Incremental {
	pub dir: PathBuf,
	pub name: String,
	pub number: u32,
	pub start: String,
	pub end: String,
}

impl Pending {
	pub(crate) fn past(&self, reached: u64, through: Option<u32>) -> bool {
		through.map_or(self.reach > reached, |through| self.number > through)
	}
}

pub(super) fn pending(covered: &str, through: Option<u32>) -> miette::Result<Vec<Pending>> {
	let reached = stamp::reach(covered)?;
	let url = format!("{host}/{MODULE}/", host = rsync::HOST);

	Ok(chained(
		&rsync::beneath(&System, &url, &format!("{ARCHIVE}*{SUFFIX}{EXT}"))?,
		reached,
		through,
	))
}

pub(super) fn chained(listed: &[rsync::Entry], reached: u64, through: Option<u32>) -> Vec<Pending> {
	let mut found: Vec<Pending> = listed
		.iter()
		.filter_map(pending_of)
		.filter(|pending| pending.past(reached, through))
		.collect();

	found.sort_by_key(|pending| pending.number);

	found
}

pub(super) fn pending_of(entry: &rsync::Entry) -> Option<Pending> {
	let (name, archive) = entry.name.split_once('/')?;
	let published = stamp::published(name, listen::PREFIX, SUFFIX)?;

	Some(Pending {
		number: published.number,
		reach: published.reach,
		name: name.to_string(),
		archive: archive.to_string(),
		size: entry.size,
	})
}

pub(super) fn room(root: &Path, pending: &[&Pending], at_once: u64) -> miette::Result<()> {
	let biggest = pending
		.iter()
		.map(|pending| pending.size)
		.max()
		.unwrap_or_default();

	space::require(root, biggest.saturating_mul(at_once))
}

pub(super) fn pull(
	root: &Path,
	pending: &Pending,
	downloading: &ProgressBar,
	verifying: &ProgressBar,
) -> miette::Result<()> {
	let url = url(&pending.name);

	rsync::pull(
		&System,
		&format!("{url}{archive}", archive = pending.archive),
		&root.join(&pending.archive),
		downloading,
	)?;
	rsync::checked(
		&System,
		&mut Complaint,
		keep::requested(),
		&url,
		root,
		&rsync::checksum(&pending.archive),
	)?;
	verifying.inc(1);

	Ok(())
}

pub(super) fn opened(
	root: &Path,
	pending: &Pending,
	bar: &ProgressBar,
) -> miette::Result<Incremental> {
	let dir = unpack(root, pending, bar)?;
	keep::discard(
		&mut Complaint,
		&root.join(&pending.archive),
		keep::requested(),
	)?;

	read(&dir, &pending.name, pending.number)
}

pub(super) fn release(incremental: &Incremental) -> miette::Result<()> {
	keep::discard(&mut Complaint, &incremental.dir, keep::requested())
}

fn url(name: &str) -> String {
	format!("{host}/{MODULE}/{name}/", host = rsync::HOST)
}

fn unpack(root: &Path, pending: &Pending, bar: &ProgressBar) -> miette::Result<PathBuf> {
	let tar = root.join(&pending.archive);
	let file = fs::File::open(&tar)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot open {}", tar.display()))?;

	tar::Archive::new(bar.wrap_read(file))
		.unpack(root)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot unpack {}", tar.display()))?;

	let inner = root.join(stem(&pending.archive));
	if !inner.is_dir() {
		return Err(shapeless(&pending.archive));
	}

	let dir = root.join(UNPACKED);
	if dir.exists() {
		fs::remove_dir_all(&dir)
			.into_diagnostic()
			.wrap_err_with(|| format!("cannot remove {}", dir.display()))?;
	}
	fs::rename(&inner, &dir)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot move into {}", dir.display()))?;

	Ok(dir)
}

pub(super) fn stem(archive: &str) -> &str {
	archive.strip_suffix(EXT).unwrap_or(archive)
}

pub(super) fn read(dir: &Path, name: &str, number: u32) -> miette::Result<Incremental> {
	let sequence = marker(dir, SEQUENCE)?;

	if sequence != SEQUENCE_UNDERSTOOD {
		return Err(unreadable(name, &sequence));
	}

	Ok(Incremental {
		start: marker(dir, START)?,
		end: marker(dir, END)?,
		name: name.to_string(),
		number,
		dir: dir.to_path_buf(),
	})
}

fn marker(dir: &Path, of: &str) -> miette::Result<String> {
	let path = dir.join(of);
	let read = fs::read_to_string(&path)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot read {}", path.display()))?;

	Ok(read.trim().to_string())
}

pub(super) fn weight(pending: &[&Pending]) -> u64 {
	pending.iter().map(|pending| pending.size).sum()
}

fn shapeless(archive: &str) -> miette::Report {
	miette!("{archive} held no dump directory")
}

fn unreadable(name: &str, sequence: &str) -> miette::Report {
	miette!(
		help = "rebuild the index from a full dump of the same schema",
		"{name} is written to schema {sequence}, \
			this reads schema {SEQUENCE_UNDERSTOOD}"
	)
}
