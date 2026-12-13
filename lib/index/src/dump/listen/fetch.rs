use std::{io::Write, path::Path};

use miette::miette;

use super::{
	super::{
		super::{board::Board, decide::Decide, progress},
		Mirror, rsync, space, stage,
	},
	Listen, Offer,
	announce::announce,
	download::Download,
	published::{MODULE, newest},
	pull::{Pull, pulled},
};

const EXT: &str = ".tar";

pub(crate) fn fetch(
	mirror: &Mirror<'_>,
	err: &mut dyn Write,
	keep: bool,
	root: &Path,
	offer: &Offer,
	decide: &dyn Decide,
) -> miette::Result<Option<Listen>> {
	let dump = newest(mirror.run)?.ok_or_else(|| miette!("nothing published under {MODULE}"))?;

	fetch_named(
		mirror,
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
	mirror: &Mirror<'_>,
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
	let http_url = format!(
		"{host}/{MODULE}/{dump}/",
		host = mirror.base,
		dump = download.dump
	);
	let archive = rsync::biggest(mirror.run, &url, EXT)?;

	announce(err, download.dump, download.offer.reason, archive.size)?;

	if !progress::confirm(decide, "download", download.offer.default)? {
		return Ok(None);
	}

	space::require(
		download.root,
		space::unpacking(&download.root.join(&archive.name), archive.size),
	)?;

	Board::of(mirror.clock, &stage::LISTEN, &archive.size).map_or_else(Err, |board| {
		pulled(
			&board,
			err,
			&Pull {
				archive: &archive,
				http_url: &http_url,
				keep,
				mirror,
				root: download.root,
				url: &url,
			},
		)
		.map(Some)
	})
}
