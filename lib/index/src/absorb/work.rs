use std::{
	fs,
	path::{Path, PathBuf},
};

use miette::{IntoDiagnostic, WrapErr};
use serde::{Deserialize, Serialize};

use super::super::{
	index::{Gap, Meta},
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
	pub work: PathBuf,
	pub into: PathBuf,
}

#[derive(Clone, Deserialize, Serialize)]
pub(super) struct Reach {
	pub covered: String,
	#[serde(default)]
	pub through: Option<u32>,
	pub gap: Vec<Gap>,
	pub absorbed: u32,
}

pub(super) fn open(dir: &Path, from: &str) -> miette::Result<PathBuf> {
	work::opened(dir, DIR, FROM, &format!("{FORMAT} {from}"))
}

pub(super) fn merging(dir: &Path, work: &Path, covered: &str) -> miette::Result<Merge> {
	Ok(Merge {
		index: dir.to_path_buf(),
		work: work.to_path_buf(),
		into: work::opened(work, MERGE, AT, covered)?,
	})
}

pub(super) fn reach(work: &Path, meta: &Meta) -> Reach {
	held(work).unwrap_or_else(|| Reach {
		covered: meta.covered().to_string(),
		through: meta.through,
		gap: meta.gap.clone(),
		absorbed: 0,
	})
}

pub(super) fn reached(work: &Path, reach: &Reach) -> miette::Result<()> {
	let content = serde_json::to_string(reach).into_diagnostic()?;

	partial::write(&work.join(REACH), |partial| {
		fs::write(partial, &content)
			.into_diagnostic()
			.wrap_err_with(|| format!("cannot write {}", partial.display()))?;

		Ok(())
	})
}

pub(super) fn delta(work: &Path, of: &str) -> PathBuf {
	work.join(DELTA).join(of)
}

pub(super) fn read(work: &Path, of: &str) -> String {
	format!(
		"read_parquet('{delta}/*.parquet')",
		delta = delta(work, of).display()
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
