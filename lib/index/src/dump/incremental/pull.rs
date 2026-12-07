use std::{io::Write, path::Path};

use indicatif::ProgressBar;
use listen_process::Run;

use super::{super::rsync, pending::Pending, url::dump_url};

pub(in crate::dump) fn pull(
	run: &dyn Run,
	err: &mut dyn Write,
	keep: bool,
	root: &Path,
	pending: &Pending,
	downloading: &ProgressBar,
	verifying: &ProgressBar,
) -> miette::Result<()> {
	let url = dump_url(&pending.name);

	rsync::pull(
		run,
		&format!("{url}{archive}", archive = pending.archive),
		&root.join(&pending.archive),
		downloading,
	)?;
	rsync::checked(
		run,
		err,
		keep,
		&url,
		root,
		&rsync::checksum(&pending.archive),
	)?;
	verifying.inc(1);

	Ok(())
}
