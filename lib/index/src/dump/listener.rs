use std::io::{BufRead, BufReader, Read};

use listen_clock::Wall;
use listen_process::System;
use miette::{IntoDiagnostic, miette};
use serde::Deserialize;

use super::{
	super::{
		board::{Board, Planned},
		progress::Measure,
	},
	listen, rsync, stamp,
};

const MODULE: &str = "listenbrainz/incremental";
const SUFFIX: &str = "-incremental";
const ARCHIVE: &str = "listenbrainz-listens-dump-";
const EXT: &str = ".tar.zst";
const OVER: &str = "https://data.metabrainz.org/pub/musicbrainz";
const LISTENS: &str = ".listens";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
	Name,
}

impl Planned for Stage {
	type Cost = u64;

	fn title(self) -> &'static str {
		"name"
	}

	fn measure(self, size: &u64) -> Measure {
		Measure::Byte(*size)
	}
}

const READ: usize = 64 * 1024;
const AT_MOST: usize = 1;

#[derive(Deserialize)]
struct Listener {
	user_id: u32,
	user_name: String,
}

pub(super) struct Published {
	pub(super) url: String,
	pub(super) size: u64,
	pub(super) reach: u64,
}

pub(crate) struct Search {
	pub id: Option<u32>,
	pub reach: Option<u64>,
}

pub(super) fn named(username: &str, past: Option<u64>) -> miette::Result<Search> {
	let mut search = Search {
		id: None,
		reach: past,
	};

	for published in latest()? {
		if !unread(&published, past) {
			continue;
		}

		search.reach = Some(published.reach);

		if let Some(id) = read(&published, username)? {
			search.id = Some(id);
			return Ok(search);
		}
	}

	Ok(search)
}

pub(super) fn unread(published: &Published, past: Option<u64>) -> bool {
	past.is_none_or(|reach| published.reach > reach)
}

fn latest() -> miette::Result<Vec<Published>> {
	let url = format!("{host}/{MODULE}/", host = rsync::HOST);

	let mut found: Vec<Published> =
		rsync::beneath(&System, &url, &format!("{ARCHIVE}*{SUFFIX}{EXT}"))?
			.iter()
			.filter_map(published_of)
			.collect();

	found.sort_by_key(|published| std::cmp::Reverse(published.reach));
	found.truncate(AT_MOST);

	Ok(found)
}

pub(super) fn published_of(entry: &rsync::Entry) -> Option<Published> {
	let (dir, archive) = entry.name.split_once('/')?;

	Some(Published {
		reach: stamp::published(dir, listen::PREFIX, SUFFIX)?.reach,
		url: format!("{OVER}/{MODULE}/{dir}/{archive}"),
		size: entry.size,
	})
}

fn read(published: &Published, username: &str) -> miette::Result<Option<u32>> {
	let board = Board::of(&Wall, &[Stage::Name], &published.size)?;

	board.run(Stage::Name, |bar| {
		let body = listen_agent::shared()
			.get(&published.url)
			.call()
			.map_err(|e| unreachable_dump(&published.url, &e.to_string()))?
			.into_body()
			.into_reader();

		listed(bar.wrap_read(body), username)
	})
}

fn listed(read: impl Read, username: &str) -> miette::Result<Option<u32>> {
	let mut archive = tar::Archive::new(zstd::Decoder::new(read).into_diagnostic()?);

	for entry in archive.entries().into_diagnostic()? {
		let entry = entry.into_diagnostic()?;

		if !entry
			.path()
			.into_diagnostic()?
			.to_string_lossy()
			.ends_with(LISTENS)
		{
			continue;
		}

		if let Some(id) = lined(entry, username)? {
			return Ok(Some(id));
		}
	}

	Ok(None)
}

pub(super) fn lined(read: impl Read, username: &str) -> miette::Result<Option<u32>> {
	let needle = needle(username)?;
	let mut reader = BufReader::with_capacity(READ, read);
	let mut line = Vec::new();

	loop {
		line.clear();

		if reader.read_until(b'\n', &mut line).into_diagnostic()? == 0 {
			return Ok(None);
		}

		if !String::from_utf8_lossy(&line).contains(&needle) {
			continue;
		}

		if let Ok(listener) = serde_json::from_slice::<Listener>(&line)
			&& listener.user_name == username
		{
			return Ok(Some(listener.user_id));
		}
	}
}

pub(super) fn needle(username: &str) -> miette::Result<String> {
	Ok(format!(
		"\"user_name\":{quoted}",
		quoted = serde_json::to_string(username).into_diagnostic()?
	))
}

fn unreachable_dump(url: &str, reason: &str) -> miette::Report {
	miette!(
		help = "the listens dump is what names a listener, the run goes on without it",
		"failed to fetch {url}\n{reason}"
	)
}
