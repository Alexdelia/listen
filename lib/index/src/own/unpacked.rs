use std::{io::Write, path::Path};

use crate::dump::{self, Listen};

use super::notice::unpacked_unstamped;

pub fn unpacked(err: &mut dyn Write, cache: &Path) -> miette::Result<Option<String>> {
	Ok(dumped(err, cache)?.map(|listen| listen.name))
}

pub(super) fn dumped(err: &mut dyn Write, cache: &Path) -> miette::Result<Option<Listen>> {
	let Some(listen) = dump::unpacked(cache)? else {
		return Ok(None);
	};

	if !stamped(&listen.name) {
		unpacked_unstamped(err, &listen.name)?;
		return Ok(None);
	}

	Ok(Some(listen))
}

#[must_use = "a name without a timestamp is not refused here, the caller has to leave it out"]
pub fn stamped(name: &str) -> bool {
	dump::reach(name).is_ok()
}
