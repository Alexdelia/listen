use std::{io::Write, path::Path};

use listen_clock::Clock;
use listen_process::Run;

use crate::decide::Decide;

use super::{music_brainz, root::root};

pub(crate) fn artist_link(
	run: &dyn Run,
	clock: &dyn Clock,
	err: &mut dyn Write,
	keep: bool,
	cache: &Path,
	link: &Path,
	decide: &dyn Decide,
) -> miette::Result<()> {
	if link.exists() {
		return Ok(());
	}

	music_brainz::build(run, clock, err, keep, &root(cache)?, link, decide)
}
