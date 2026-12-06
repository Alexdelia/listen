use std::{
	fs,
	io::Write,
	path::{Path, PathBuf},
};

use miette::{IntoDiagnostic as _, WrapErr as _};
use serde::{Deserialize, Serialize};

use super::super::{
	index::{Gap, Meta},
	literal::literal,
	partial, work,
};

pub(super) use work::{ARTIST, LIBRARY, STAT, publish, release};

const DIR: &str = "absorb";
const FROM: &str = "from";
const REACH: &str = "reach.json";
const FORMAT: u32 = 2;

const DELTA: &str = "delta";
const MERGE: &str = "merge";
const AT: &str = "at";

pub(super) struct Merge {
	pub index: PathBuf,
	pub into: PathBuf,
	pub work: PathBuf,
}

#[derive(Clone, Deserialize, Serialize)]
pub(super) struct Reach {
	pub absorbed: u32,
	pub covered: String,
	pub gap: Vec<Gap>,
	#[serde(default)]
	pub through: Option<u32>,
}

pub(super) fn open(dir: &Path, from: &str) -> miette::Result<PathBuf> {
	work::opened(dir, DIR, FROM, &format!("{FORMAT} {from}"))
}

pub(super) fn merging(dir: &Path, work: &Path, covered: &str) -> miette::Result<Merge> {
	Ok(Merge {
		index: dir.to_path_buf(),
		into: work::opened(work, MERGE, AT, covered)?,
		work: work.to_path_buf(),
	})
}

pub(super) fn reach(work: &Path, meta: &Meta) -> Reach {
	held(work).unwrap_or_else(|| Reach {
		absorbed: 0,
		covered: meta.covered().to_owned(),
		gap: meta.gap.clone(),
		through: meta.through,
	})
}

pub(super) fn reached(
	work: &Path,
	reach: &Reach,
	keep: bool,
	err: &mut dyn Write,
) -> miette::Result<()> {
	serde_json::to_string(reach)
		.into_diagnostic()
		.map_or_else(Err, |content| {
			partial::write(&work.join(REACH), keep, err, |partial| {
				fs::write(partial, &content)
					.into_diagnostic()
					.wrap_err_with(|| format!("cannot write {}", partial.display()))
			})
		})
}

pub(super) fn delta(work: &Path, of: &str) -> PathBuf {
	work.join(DELTA).join(of)
}

pub(super) fn read(work: &Path, of: &str) -> String {
	format!(
		"read_parquet({delta})",
		delta = literal(&format!("{}/*.parquet", delta(work, of).display()))
	)
}

pub(super) fn folded(work: &Path, of: &str) -> bool {
	let Ok(read) = fs::read_dir(delta(work, of)) else {
		return false;
	};

	read.filter_map(Result::ok)
		.any(|entry| entry.path().extension().is_some_and(|ext| ext == "parquet"))
}

fn held(work: &Path) -> Option<Reach> {
	serde_json::from_str(&fs::read_to_string(work.join(REACH)).ok()?).ok()
}
