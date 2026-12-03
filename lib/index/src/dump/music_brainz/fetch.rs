use std::{io::Write, path::Path};

use listen_process::Run;

use super::{
	super::{
		super::{board::Board, keep},
		rsync,
		stage::Stage,
	},
	archive::{self, NAME as ARCHIVE},
	load::load,
	unpack::unpack,
};

const SUMS: &str = "SHA256SUMS";

pub(super) struct Fetch<'fetch> {
	pub keep: bool,
	pub link: &'fetch Path,
	pub root: &'fetch Path,
	pub run: &'fetch dyn Run,
	pub url: &'fetch str,
}

pub(super) fn fetched(
	board: &Board<'_, Stage>,
	err: &mut dyn Write,
	fetch: &Fetch<'_>,
) -> miette::Result<()> {
	let Fetch {
		keep,
		link,
		root,
		run,
		url,
	} = *fetch;

	board.run(Stage::Download, |bar| {
		rsync::pull(run, &format!("{url}{ARCHIVE}"), &archive::path(root), bar)
	})?;
	board.run(Stage::Verify, |_| {
		rsync::checked(run, err, keep, url, root, SUMS)
	})?;

	let table = board.run(Stage::Unpack, |bar| unpack(run, root, bar))?;
	board.run(Stage::Relation, |_| load(&table, link, keep, err))?;

	keep::discard(err, &archive::path(root), keep)?;
	keep::discard(err, &table, keep)
}
