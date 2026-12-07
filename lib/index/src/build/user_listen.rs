use std::path::Path;

use crate::literal::literal;

use super::{super::index::layout::USER_LISTEN, library, pool::Pool, scan::Scan, stage::Stage};

pub(super) fn of(
	scan: &Scan<'_>,
	dir: &Path,
	library: &Path,
	pool: &Pool,
	recording: &Path,
) -> miette::Result<u64> {
	let into = dir.join(USER_LISTEN);

	scan.bucketed(&into, Stage::Listen, &|bucket| {
		format!(
			"
select l.user_id, r.recording_id, l.plays
from {library} l
semi join {pool} u on u.user_id = l.user_id
join read_parquet({recording}) r on r.mbid = l.mbid
",
			library = library::read_bucket(library, bucket),
			pool = pool.read(),
			recording = literal(&recording.to_string_lossy())
		)
	})
	.map_or_else(Err, |()| scan.count(&into.join("*.parquet")))
}
