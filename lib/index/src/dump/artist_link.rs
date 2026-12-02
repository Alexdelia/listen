use std::path::Path;

use crate::decide::Decide;

use super::{music_brainz, root::root};

pub(crate) fn artist_link(link: &Path, decide: &dyn Decide) -> miette::Result<()> {
	if link.exists() {
		return Ok(());
	}

	music_brainz::build(&root()?, link, decide)
}
