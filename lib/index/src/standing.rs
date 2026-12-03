use crate::index::{self, Index};

pub(super) const STANDING: &str = "the index as it stands";

#[must_use]
pub fn ready() -> bool {
	listen_cache::root().is_ok_and(|cache| index::built(&index::dir(&cache)))
}

pub fn standing() -> miette::Result<Option<Index>> {
	let dir = index::dir(&listen_cache::root()?);

	if !index::readable(&dir) {
		return Ok(None);
	}

	index::open(&dir).map(Some)
}
