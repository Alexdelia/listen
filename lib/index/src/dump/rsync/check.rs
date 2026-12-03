use std::{io::Write, path::Path};

use listen_process::Run;

use super::{digest, fetch};

pub(in crate::dump) fn checked(
	run: &dyn Run,
	err: &mut dyn Write,
	keep: bool,
	url: &str,
	root: &Path,
	checksum: &str,
) -> miette::Result<()> {
	fetch::small(run, &format!("{url}{checksum}"), &root.join(checksum))?;
	digest::verify(run, err, root, checksum)?;

	fetch::forget(err, keep, root, &[checksum])
}
