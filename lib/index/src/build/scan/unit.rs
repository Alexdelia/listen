use std::{
	fs,
	path::{Path, PathBuf},
};

use miette::{IntoDiagnostic as _, WrapErr as _};

use crate::{index, index::layout::BUCKET, shard};

pub(super) struct Unit {
	pub into: PathBuf,
	pub select: String,
}

pub(super) fn bucketed(into: &Path, query: &dyn Fn(u32) -> String) -> Vec<Unit> {
	(0..BUCKET)
		.map(|bucket| Unit {
			into: into.join(index::layout::shard(bucket)),
			select: query(bucket),
		})
		.collect()
}

pub(super) fn created(dir: &Path) -> miette::Result<()> {
	fs::create_dir_all(dir)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot create {}", dir.display()))
}

pub(super) fn sliced(
	into: &Path,
	shard: &[String],
	batch: usize,
	query: &dyn Fn(&str) -> String,
) -> Vec<Unit> {
	let per = shard.len().div_ceil(batch);

	shard
		.chunks(per.max(1))
		.enumerate()
		.map(|(step, chunk)| Unit {
			into: into.join(format!("{step}.parquet")),
			select: query(&shard::quoted(chunk)),
		})
		.collect()
}
