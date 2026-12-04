use std::path::Path;

use crate::open;

use super::{declare, output, verify::Info};

pub(super) fn run(
	path: &Path,
	mbid: &str,
	found: Option<(&Info, &str)>,
	length: i64,
	recommend: bool,
) -> miette::Result<bool> {
	if let Some((info, url)) = found {
		output::found(info, length);
		output::url(url);

		if recommend {
			open::open(&listen_process::System, url)?;
		}
	}

	declare::run(path, mbid, recommend)
}
