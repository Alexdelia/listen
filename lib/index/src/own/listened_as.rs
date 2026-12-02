use std::path::Path;

use crate::{index, listener};

pub(super) fn listened_as(dir: &Path, username: &str) -> miette::Result<Option<u32>> {
	if let Some(named) = listener::of(username)? {
		return Ok(Some(named));
	}

	Ok(index::meta::own(dir))
}
