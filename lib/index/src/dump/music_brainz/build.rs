use std::{io::Write, path::Path};

use console::style;
use miette::miette;

use super::{
	super::{
		super::{board::Board, decide::Decide, progress},
		Mirror, rsync, space, stage,
	},
	archive::{self, NAME as ARCHIVE},
	fetch::{Fetch, fetched},
};

const MODULE: &str = "data/fullexport";

pub(in crate::dump) fn build(
	mirror: &Mirror<'_>,
	err: &mut dyn Write,
	keep: bool,
	root: &Path,
	link: &Path,
	decide: &dyn Decide,
) -> miette::Result<()> {
	let dump = rsync::latest_marker(mirror.run, err, keep, MODULE, root)?;
	let url = format!("{host}/{MODULE}/{dump}/", host = rsync::HOST);
	let http_url = format!("{host}/{MODULE}/{dump}/", host = mirror.base);
	let archive = rsync::list(mirror.run, &url)?
		.into_iter()
		.find(|entry| entry.name == ARCHIVE)
		.ok_or_else(|| miette!("no {ARCHIVE} inside {dump}"))?;

	space::require(root, space::unpacking(&archive::path(root), archive.size))?;
	announce(err, &dump, archive.size)?;

	if !progress::confirm(decide, "download", true)? {
		return Err(refused());
	}

	Board::of(mirror.clock, &stage::MUSIC_BRAINZ, &archive.size).map_or_else(Err, |board| {
		fetched(
			&board,
			err,
			&Fetch {
				http_url: &http_url,
				keep,
				link,
				mirror,
				root,
				size: archive.size,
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
