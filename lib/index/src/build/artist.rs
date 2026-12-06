use std::path::Path;

use crate::literal::literal;

use super::{super::index::layout::RECORDING_ARTIST, scan::Scan, stage::Stage, work::ARTIST};

pub(super) fn of(scan: &Scan<'_>, dir: &Path, recording: &Path) -> miette::Result<()> {
	let table = literal(&recording.to_string_lossy());

	scan.batched(Stage::Artist, ARTIST, &|shard| {
		format!(
			"
select distinct r.recording_id, unnest(l.artist_credit_mbids)::uuid as artist_mbid
from read_parquet({shard}) l
join read_parquet({table}) r on r.mbid::varchar = l.recording_mbid
where l.artist_credit_mbids is not null
"
		)
	})
	.map_or_else(Err, |partial| {
		scan.step(
			Stage::Credit,
			&dir.join(RECORDING_ARTIST),
			&format!(
				"
select distinct recording_id, artist_mbid
from read_parquet({partial})
",
				partial = literal(&format!("{}/*.parquet", partial.display()))
			),
		)
	})
}
