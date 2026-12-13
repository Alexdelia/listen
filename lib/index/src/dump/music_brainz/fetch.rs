use std::{io::Write, path::Path};

use super::{
	super::{
		super::{board::Board, keep},
		Mirror, rsync,
		stage::Stage,
		transfer::{self, Adopt},
	},
	archive::{self, NAME as ARCHIVE},
	load::load,
	unpack::unpack,
};

const SUMS: &str = "SHA256SUMS";

pub(super) struct Fetch<'fetch> {
	pub http_url: &'fetch str,
	pub keep: bool,
	pub link: &'fetch Path,
	pub mirror: &'fetch Mirror<'fetch>,
	pub root: &'fetch Path,
	pub size: u64,
	pub url: &'fetch str,
}

pub(super) fn fetched(
	board: &Board<'_, Stage>,
	err: &mut dyn Write,
	fetch: &Fetch<'_>,
) -> miette::Result<()> {
	let Fetch {
		http_url,
		keep,
		link,
		mirror,
		root,
		size,
		url,
	} = *fetch;

	board.run(Stage::Download, |bar| {
		transfer::pulled(
			Adopt::Refused,
			mirror.download,
			mirror.clock,
			&archive::path(root),
			size,
			&format!("{http_url}{ARCHIVE}"),
			bar,
		)
	})?;
	board.run(Stage::Verify, |_| {
		rsync::checked(mirror.run, err, keep, url, root, SUMS)
	})?;

	let table = board.run(Stage::Unpack, |bar| unpack(mirror.run, root, bar))?;
	board.run(Stage::Relation, |_| load(&table, link, keep, err))?;

	keep::discard(err, &archive::path(root), keep)?;
	keep::discard(err, &table, keep)
}
