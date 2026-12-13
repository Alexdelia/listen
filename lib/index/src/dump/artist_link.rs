use std::{io::Write, path::Path};

use crate::decide::Decide;

use super::{Mirror, music_brainz, root::root};

pub(crate) fn artist_link(
	mirror: &Mirror<'_>,
	err: &mut dyn Write,
	keep: bool,
	cache: &Path,
	link: &Path,
	decide: &dyn Decide,
) -> miette::Result<()> {
	if link.exists() {
		return Ok(());
	}

	music_brainz::build(mirror, err, keep, &root(cache)?, link, decide)
}
