use std::io::Write;

use crate::music_brainz::auth;

type Read = dyn Fn(&mut dyn Write) -> miette::Result<Option<auth::Client>>;

pub(in crate::sync) fn client(
	enabled: bool,
	read: &Read,
	err: &mut dyn Write,
) -> miette::Result<Option<auth::Client>> {
	if !enabled {
		return Ok(None);
	}

	read(err)
}
