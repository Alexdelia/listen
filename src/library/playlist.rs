use std::{
	collections::{HashMap, HashSet},
	fs,
	path::{Path, PathBuf},
};

use miette::{IntoDiagnostic, WrapErr};

use crate::declaration::{Q, Source};

use super::file;

pub(crate) const DIR: &str = "./output/playlist";

pub(crate) const PREFIX: &str = "+q";

pub(crate) const EXT: &str = "m3u";

pub(crate) fn q_stem(q: Q) -> String {
	format!("{PREFIX}{q}")
}

pub(crate) fn q_path_in(dir: &Path, q: Q) -> PathBuf {
	dir.join(q_stem(q)).with_extension(EXT)
}

pub(crate) fn path_in(dir: &Path, playlist: &str) -> PathBuf {
	dir.join(playlist).with_extension(EXT)
}

pub(crate) fn parse_q(name: &str) -> miette::Result<Q> {
	let q = name.trim_start_matches(PREFIX);
	q.parse()
		.into_diagnostic()
		.wrap_err_with(|| format!("failed to parse q from {name}: expected a u8, got {q}"))
}

pub(crate) fn header(content: &str) -> String {
	content
		.lines()
		.take_while(|line| line.starts_with('#'))
		.collect::<Vec<_>>()
		.join("\n")
}

pub(crate) fn parse_content(content: &str) -> HashSet<Source> {
	let mut set = HashSet::<Source>::new();

	for line in content.lines() {
		if line.starts_with('#') {
			continue;
		}

		let Some(source) = Path::new(line)
			.file_stem()
			.and_then(|stem| stem.to_str())
			.and_then(|stem| stem.parse().ok())
		else {
			continue;
		};

		set.insert(source);
	}

	set
}

#[derive(Default)]
pub(crate) struct Existing {
	pub q: HashMap<Q, HashSet<Source>>,
	pub playlist: HashMap<String, HashSet<Source>>,
}

pub(crate) fn existing_in(dir: &Path) -> miette::Result<Existing> {
	let mut ret = Existing::default();

	for found in file::with_extension(dir, EXT)? {
		let list = parse_content(
			&fs::read_to_string(&found.path)
				.into_diagnostic()
				.wrap_err_with(|| format!("cannot read {}", found.path.display()))?,
		);

		if found.stem.starts_with(PREFIX) {
			ret.q.insert(parse_q(&found.stem)?, list);
		} else {
			ret.playlist.insert(found.stem, list);
		}
	}

	Ok(ret)
}
