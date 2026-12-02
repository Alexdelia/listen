use std::path::Path;

use super::{digest, fetch};

pub(in crate::dump) fn checked(url: &str, root: &Path, checksum: &str) -> miette::Result<()> {
	fetch::small(&format!("{url}{checksum}"), &root.join(checksum))?;
	digest::verify(root, checksum)?;

	fetch::forget(root, &[checksum])
}
