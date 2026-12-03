use std::path::{Path, PathBuf};

use super::{super::index::layout::RECORDING, library, scan::Scan, stage::Stage};

pub(super) fn of(scan: &Scan<'_>, dir: &Path, library: &Path) -> miette::Result<PathBuf> {
	let into = dir.join(RECORDING);

	scan.step(
		Stage::Recording,
		&into,
		&format!(
			"
select
	(row_number() over (order by mbid) - 1)::uinteger as recording_id,
	mbid
from {library}
group by mbid
",
			library = library::read(library)
		),
	)
	.map(|()| into)
}
