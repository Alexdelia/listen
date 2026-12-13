use std::{io::Write, path::Path};

use super::{
	super::{
		super::{board::Board, keep},
		Mirror,
		rsync::{self, Entry},
		stage::Stage,
		transfer::{self, Adopt},
	},
	Listen,
	find::name_of,
	unpack::unpack,
};

pub(super) struct Pull<'pull> {
	pub archive: &'pull Entry,
	pub http_url: &'pull str,
	pub keep: bool,
	pub mirror: &'pull Mirror<'pull>,
	pub root: &'pull Path,
	pub url: &'pull str,
}

pub(super) fn pulled(
	board: &Board<'_, Stage>,
	err: &mut dyn Write,
	pull: &Pull<'_>,
) -> miette::Result<Listen> {
	let Pull {
		archive,
		http_url,
		keep,
		mirror,
		root,
		url,
	} = *pull;
	let tar = root.join(&archive.name);

	board.run(Stage::Download, |bar| {
		transfer::pulled(
			Adopt::Allowed,
			mirror.download,
			mirror.clock,
			&tar,
			archive.size,
			&format!("{http_url}{name}", name = archive.name),
			bar,
		)
	})?;
	board.run(Stage::Verify, |_| {
		rsync::checked(
			mirror.run,
			err,
			keep,
			url,
			root,
			&rsync::checksum(&archive.name),
		)
	})?;

	let dir = board.run(Stage::Unpack, |bar| unpack(&tar, root, bar))?;
	keep::discard(err, &tar, keep)?;

	Ok(Listen {
		name: name_of(&dir),
		dir,
	})
}
