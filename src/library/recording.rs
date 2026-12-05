use std::{
	collections::HashSet,
	path::{Path, PathBuf},
};

use crate::declaration::Source;

use super::file;

pub(crate) const DIR: &str = "./output/recording";

pub(crate) const EXT: &str = "mp3";

pub(crate) fn path(source: Source) -> PathBuf {
	path_in(Path::new(DIR), source)
}

pub(crate) fn path_in(dir: &Path, source: Source) -> PathBuf {
	dir.join(source.to_string()).with_extension(EXT)
}

pub(crate) fn existing_in(dir: &Path) -> miette::Result<HashSet<Source>> {
	file::with_extension(dir, EXT).map(|found_list| {
		found_list
			.iter()
			.filter_map(|found| found.stem.parse().ok())
			.collect()
	})
}
