use std::{io::Write, path::Path};

use listen_clock::Clock;
use listen_process::Run;
use miette::miette;

use super::{
	super::{
		super::{board::Board, decide::Decide, progress},
		rsync, space, stage,
	},
	Listen, Offer,
	announce::announce,
	download::Download,
	published::{MODULE, newest},
	pull::{Pull, pulled},
};

const EXT: &str = ".tar";

pub(crate) fn fetch(
	run: &dyn Run,
	clock: &dyn Clock,
	err: &mut dyn Write,
	keep: bool,
	root: &Path,
	offer: &Offer,
	decide: &dyn Decide,
) -> miette::Result<Option<Listen>> {
	let dump = newest(run)?.ok_or_else(|| miette!("nothing published under {MODULE}"))?;

	fetch_named(
		run,
		clock,
		err,
		keep,
		&Download {
			dump: &dump,
			offer,
			root,
		},
		decide,
	)
}

pub(crate) fn fetch_named(
	run: &dyn Run,
	clock: &dyn Clock,
	err: &mut dyn Write,
	keep: bool,
	download: &Download<'_>,
	decide: &dyn Decide,
) -> miette::Result<Option<Listen>> {
	let url = format!(
		"{host}/{MODULE}/{dump}/",
		host = rsync::HOST,
		dump = download.dump
	);
	let archive = rsync::biggest(run, &url, EXT)?;

	announce(err, download.dump, download.offer.reason, archive.size)?;

	if !progress::confirm(decide, "download", download.offer.default)? {
		return Ok(None);
	}

	space::require(
		download.root,
		space::unpacking(&download.root.join(&archive.name), archive.size),
	)?;

	Board::of(clock, &stage::LISTEN, &archive.size).map_or_else(Err, |board| {
		pulled(
			&board,
			err,
			&Pull {
				archive: &archive,
				keep,
				root: download.root,
				run,
				url: &url,
			},
		)
		.map(Some)
	})
}
