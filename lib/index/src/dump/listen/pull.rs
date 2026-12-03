use std::{io::Write, path::Path};

use listen_process::Run;

use super::{
	super::{
		super::{board::Board, keep},
		rsync::{self, Entry},
		stage::Stage,
	},
	Listen,
	find::name_of,
	unpack::unpack,
};

pub(super) struct Pull<'pull> {
	pub archive: &'pull Entry,
	pub keep: bool,
	pub root: &'pull Path,
	pub run: &'pull dyn Run,
	pub url: &'pull str,
}

pub(super) fn pulled(
	board: &Board<'_, Stage>,
	err: &mut dyn Write,
	pull: &Pull<'_>,
) -> miette::Result<Listen> {
	let Pull {
		archive,
		keep,
		root,
		run,
		url,
	} = *pull;
	let tar = root.join(&archive.name);

	board.run(Stage::Download, |bar| {
		rsync::pull(run, &format!("{url}{name}", name = archive.name), &tar, bar)
	})?;
	board.run(Stage::Verify, |_| {
		rsync::checked(run, err, keep, url, root, &rsync::checksum(&archive.name))
	})?;

	let dir = board.run(Stage::Unpack, |bar| unpack(&tar, root, bar))?;
	keep::discard(err, &tar, keep)?;

	Ok(Listen {
		name: name_of(&dir),
		dir,
	})
}
