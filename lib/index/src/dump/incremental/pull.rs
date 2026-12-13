use std::{io::Write, path::Path};

use super::{
	super::{
		Mirror, rsync,
		transfer::{self, Adopt},
	},
	pending::Pending,
	url::{dump_url, http_dump_url},
};
use indicatif::ProgressBar;

pub(in crate::dump) fn pull(
	mirror: &Mirror<'_>,
	err: &mut dyn Write,
	keep: bool,
	root: &Path,
	pending: &Pending,
	downloading: &ProgressBar,
	verifying: &ProgressBar,
) -> miette::Result<()> {
	let url = dump_url(&pending.name);
	let http_url = http_dump_url(mirror.base, &pending.name);

	transfer::pulled(
		Adopt::Allowed,
		mirror.download,
		mirror.clock,
		&root.join(&pending.archive),
		pending.size,
		&format!("{http_url}{archive}", archive = pending.archive),
		downloading,
	)?;
	rsync::checked(
		mirror.run,
		err,
		keep,
		&url,
		root,
		&rsync::checksum(&pending.archive),
	)?;
	verifying.inc(1);

	Ok(())
}
