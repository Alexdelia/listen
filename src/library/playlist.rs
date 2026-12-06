use std::{
	collections::{HashMap, HashSet},
	ffi::OsStr,
	fs,
	path::{Path, PathBuf},
};

use miette::{IntoDiagnostic as _, WrapErr as _};

use crate::declaration::{Quality, Source};

use super::file;

pub(crate) const DIR: &str = "./output/playlist";

pub(crate) const PREFIX: &str = "+q";

pub(crate) const EXT: &str = "m3u";

#[derive(Default)]
pub(crate) struct Existing {
	pub playlist: HashMap<String, HashSet<Source>>,
	pub quality: HashMap<Quality, HashSet<Source>>,
}

pub(crate) fn q_stem(quality: Quality) -> String {
	format!("{PREFIX}{quality}")
}

pub(crate) fn q_path_in(dir: &Path, quality: Quality) -> PathBuf {
	dir.join(q_stem(quality)).with_extension(EXT)
}

pub(crate) fn path_in(dir: &Path, playlist: &str) -> PathBuf {
	dir.join(playlist).with_extension(EXT)
}

pub(crate) fn parse_q(name: &str) -> miette::Result<Quality> {
	let number = name.trim_start_matches(PREFIX);
	number
		.parse()
		.into_diagnostic()
		.wrap_err_with(|| format!("failed to parse q from {name}: expected a u8, got {number}"))
}

pub(crate) fn header(content: &str) -> String {
	content
		.lines()
		.take_while(|line| line.starts_with('#'))
		.collect::<Vec<_>>()
		.join("\n")
}

pub(crate) fn parse_content(content: &str) -> HashSet<Source> {
	content
		.lines()
		.filter(|line| !line.starts_with('#'))
		.filter_map(|line| {
			Path::new(line)
				.file_stem()
				.and_then(OsStr::to_str)?
				.parse()
				.ok()
		})
		.collect()
}

pub(crate) fn existing_in(dir: &Path) -> miette::Result<Existing> {
	let mut existing = Existing::default();

	for found in file::with_extension(dir, EXT)? {
		let list = parse_content(
			&fs::read_to_string(&found.path)
				.into_diagnostic()
				.wrap_err_with(|| format!("cannot read {}", found.path.display()))?,
		);

		if found.stem.starts_with(PREFIX) {
			drop(existing.quality.insert(parse_q(&found.stem)?, list));
		} else {
			drop(existing.playlist.insert(found.stem, list));
		}
	}

	Ok(existing)
}
