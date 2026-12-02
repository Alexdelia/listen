use crate::index::{self, Index};

pub(super) const STANDING: &str = "the index as it stands";

#[must_use]
pub fn ready() -> bool {
	index::dir().is_ok_and(|dir| index::built(&dir))
}

pub fn standing() -> miette::Result<Option<Index>> {
	let dir = index::dir()?;

	if !index::readable(&dir) {
		return Ok(None);
	}

	index::open(&dir).map(Some)
}
