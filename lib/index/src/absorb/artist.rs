use std::{io::Write, path::Path};

use super::{
	super::{board::Board, index::layout::RECORDING_ARTIST, part},
	stage::Stage,
	work::{self, ARTIST, Merge},
};

pub(super) fn of(
	db: &duckdb::Connection,
	board: &Board<'_, Stage>,
	merge: &Merge,
	recording: &Path,
	keep: bool,
	err: &mut dyn Write,
) -> miette::Result<()> {
	part::step(
		db,
		board,
		Stage::Credit,
		&merge.into.join(RECORDING_ARTIST),
		&format!(
			"
select distinct recording_id, artist_mbid
from (
	select recording_id, artist_mbid from read_parquet('{held}')
	union all
	select r.recording_id, a.artist_mbid
	from {artist} a
	join read_parquet('{recording}') r on r.mbid = a.mbid
)
",
			held = merge.index.join(RECORDING_ARTIST).display(),
			artist = work::read(&merge.work, ARTIST),
			recording = recording.display()
		),
		keep,
		err,
	)
}
