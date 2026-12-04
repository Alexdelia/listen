use std::{io, path::Path};

use console::style;
use id3::{Error, ErrorKind, Tag, TagLike};
use miette::miette;

use crate::declaration::Source;

use super::{recording, sparse};

const ARTIST_SEPARATOR: &str = " & ";
pub(super) const PLAIN_SEPARATOR: &str = " - ";

pub(crate) const ARTIST: &str = "TPE1";
pub(crate) const TITLE: &str = "TIT2";
pub(crate) const TITLE_SORT: &str = "TSOT";
pub(crate) const ARTIST_SORT: &str = "TSOP";

pub(crate) type Sort = (bool, String, bool, String);

const SORT_FRAME: [&str; 4] = [ARTIST, TITLE, ARTIST_SORT, TITLE_SORT];

pub(crate) fn sort(source: Source) -> miette::Result<Sort> {
	sort_in(Path::new(recording::DIR), source)
}

pub(crate) fn sort_in(dir: &Path, source: Source) -> miette::Result<Sort> {
	let path = recording::path_in(dir, source);

	match sparse::read(&path, &SORT_FRAME) {
		Ok(tag) => Ok(of(&tag)),
		Err(e) if nameless(&e) => Ok(unnamed()),
		Err(e) => {
			let path = path.to_string_lossy();
			Err(miette!(
				help = format!("delete {path} and let the next run download it again"),
				"failed to read the tag of {path}\n{e}"
			))
		}
	}
}

pub(crate) fn artist(tag: &Tag) -> String {
	joined(values(tag, ARTIST))
}

pub(crate) fn title_artist(source: Source) -> Option<(String, String)> {
	title_artist_in(Path::new(recording::DIR), source)
}

pub(crate) fn title_artist_in(dir: &Path, source: Source) -> Option<(String, String)> {
	let tag = sparse::read(&recording::path_in(dir, source), &[TITLE, ARTIST]).ok()?;

	let title = tag.title().unwrap_or_default().trim().to_string();
	let artist = artist(&tag);

	if title.is_empty() && artist.is_empty() {
		return None;
	}

	Some((title, artist))
}

pub(crate) fn label(source: Source) -> String {
	label_in(Path::new(recording::DIR), source)
}

pub(crate) fn label_in(dir: &Path, source: Source) -> String {
	title_artist_in(dir, source).map_or_else(String::new, |(title, artist)| join(&title, &artist))
}

pub(crate) fn plain_label_in(dir: &Path, source: Source) -> String {
	title_artist_in(dir, source).map_or_else(String::new, |(title, artist)| {
		separated(&title, &artist, PLAIN_SEPARATOR)
	})
}

pub(crate) fn join(title: &str, artist: &str) -> String {
	separated(title, artist, &format!(" {} ", style("-").dim()))
}

pub(super) fn separated(title: &str, artist: &str, separator: &str) -> String {
	let title = title.trim();
	let artist = artist.trim();

	match (title.is_empty(), artist.is_empty()) {
		(true, true) => String::new(),
		(false, true) => title.to_string(),
		(true, false) => artist.to_string(),
		(false, false) => format!("{title}{separator}{artist}"),
	}
}

pub(crate) fn unnamed() -> Sort {
	of(&Tag::default())
}

pub(super) fn nameless(e: &Error) -> bool {
	match &e.kind {
		ErrorKind::NoTag => true,
		ErrorKind::Io(e) => e.kind() == io::ErrorKind::NotFound,
		_ => false,
	}
}

pub(super) fn of(tag: &Tag) -> Sort {
	let artist = joined(values(tag, ARTIST_SORT).or_else(|| values(tag, ARTIST))).to_lowercase();
	let title = folded(text(tag, TITLE_SORT).or_else(|| tag.title()));

	(artist.is_empty(), artist, title.is_empty(), title)
}

fn values<'a>(tag: &'a Tag, id: &str) -> Option<Vec<&'a str>> {
	let values = tag
		.get(id)
		.and_then(|frame| frame.content().text_values())?
		.map(str::trim)
		.filter(|value| !value.is_empty())
		.collect::<Vec<_>>();

	(!values.is_empty()).then_some(values)
}

fn joined(values: Option<Vec<&str>>) -> String {
	values.unwrap_or_default().join(ARTIST_SEPARATOR)
}

fn text<'a>(tag: &'a Tag, id: &str) -> Option<&'a str> {
	tag.get(id)
		.and_then(|frame| frame.content().text())
		.filter(|text| !text.trim().is_empty())
}

fn folded(text: Option<&str>) -> String {
	text.unwrap_or_default().trim().to_lowercase()
}
