use std::path::Path;

use crate::index::{self, Index};

pub(super) const STANDING: &str = "the index as it stands";

#[must_use = "asking builds nothing, an index that is not ready stays so until `ensure`"]
pub fn ready(cache: &Path) -> bool {
	index::built(&index::dir(cache))
}

pub fn standing(cache: &Path) -> miette::Result<Option<Index>> {
	let dir = index::dir(cache);

	if !index::readable(&dir) {
		return Ok(None);
	}

	index::open(&dir).map(Some)
}
