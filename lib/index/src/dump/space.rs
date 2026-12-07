use std::{fs, path::Path};

use miette::miette;
use rustix::fs::statvfs;

use super::super::progress;

pub(super) fn unpacking(archive: &Path, size: u64) -> u64 {
	let alongside = size;

	size.saturating_add(alongside)
		.saturating_sub(resumed(archive))
}

pub(super) fn require(dir: &Path, need: u64) -> miette::Result<()> {
	let free = free(dir)?;

	if free >= need {
		return Ok(());
	}

	Err(short(dir, need, free))
}

fn resumed(archive: &Path) -> u64 {
	fs::metadata(archive).map_or(0, |meta| meta.len())
}

pub(super) fn free(dir: &Path) -> miette::Result<u64> {
	let stat = statvfs(dir).map_err(|reason| {
		miette!(
			"could not measure the free space of {dir}\n{reason}",
			dir = dir.display()
		)
	})?;

	Ok(stat.f_bavail.saturating_mul(stat.f_frsize))
}

fn short(dir: &Path, need: u64, free: u64) -> miette::Report {
	miette!(
		help = "peak is archive plus what unpacks beside it, archive deleted right after unpack",
		"the dump needs {need} at peak, {dir} holds {free}",
		dir = dir.display(),
		free = progress::bytes(free),
		need = progress::bytes(need)
	)
}
