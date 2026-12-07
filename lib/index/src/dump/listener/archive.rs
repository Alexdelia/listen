use std::io::Read;

use miette::IntoDiagnostic as _;
use tar::{Archive, Entries};

use super::line::lined;

const LISTENS: &str = ".listens";

pub(super) fn listed(read: &mut dyn Read, username: &str) -> miette::Result<Option<u32>> {
	zstd::Decoder::new(read)
		.into_diagnostic()
		.map_or_else(Err, |decoder| through(Archive::new(decoder), username))
}

fn through(mut archive: Archive<impl Read>, username: &str) -> miette::Result<Option<u32>> {
	archive
		.entries()
		.into_diagnostic()
		.map_or_else(Err, |entry_list| scanned(entry_list, username))
}

fn scanned(entry_list: Entries<'_, impl Read>, username: &str) -> miette::Result<Option<u32>> {
	for next in entry_list {
		let mut entry = next.into_diagnostic()?;

		if !entry.path_bytes().ends_with(LISTENS.as_bytes()) {
			continue;
		}

		if let Some(id) = lined(&mut entry, username)? {
			return Ok(Some(id));
		}
	}

	Ok(None)
}
