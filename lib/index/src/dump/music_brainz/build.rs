use std::{io::Write, path::Path};

use console::style;
use listen_clock::Clock;
use listen_process::Run;
use miette::miette;

use super::{
	super::{
		super::{board::Board, decide::Decide, progress},
		rsync, space, stage,
	},
	archive::{self, NAME as ARCHIVE},
	fetch::{Fetch, fetched},
};

const MODULE: &str = "data/fullexport";

pub(in crate::dump) fn build(
	run: &dyn Run,
	clock: &dyn Clock,
	err: &mut dyn Write,
	keep: bool,
	root: &Path,
	link: &Path,
	decide: &dyn Decide,
) -> miette::Result<()> {
	let dump = rsync::latest_marker(run, err, keep, MODULE, root)?;
	let url = format!("{host}/{MODULE}/{dump}/", host = rsync::HOST);
	let archive = rsync::list(run, &url)?
		.into_iter()
		.find(|entry| entry.name == ARCHIVE)
		.ok_or_else(|| miette!("no {ARCHIVE} inside {dump}"))?;

	space::require(root, space::unpacking(&archive::path(root), archive.size))?;
	announce(err, &dump, archive.size)?;

	if !progress::confirm(decide, "download", true)? {
		return Err(refused());
	}

	Board::of(clock, &stage::MUSIC_BRAINZ, &archive.size).map_or_else(Err, |board| {
		fetched(
			&board,
			err,
			&Fetch {
				keep,
				link,
				root,
				run,
				url: &url,
			},
		)
	})
}

fn announce(err: &mut dyn Write, dump: &str, size: u64) -> miette::Result<()> {
	progress::say(
		err,
		format!(
			"\n{}{}{}{}{}",
			style("artist relations: musicbrainz dump ").dim(),
			style(dump).dim().bold(),
			style(", ").dim(),
			style(progress::bytes(size)).dim().bold().yellow(),
			style(", 2 tables kept, archive deleted after").dim()
		),
	)
}

fn refused() -> miette::Report {
	miette!(
		help = "artist relations decide which artists count as already known, they are required",
		"cancelled"
	)
}
