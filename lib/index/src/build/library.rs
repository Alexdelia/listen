use std::path::{Path, PathBuf};

use super::{
	super::{
		index::{self, layout::BUCKET},
		play,
	},
	scan::Scan,
	stage::Stage,
	work::LIBRARY,
};

pub(super) const BUCKETED: &str = "library_bucket";

pub(super) fn of(scan: &Scan<'_>) -> miette::Result<PathBuf> {
	let into = scan.work().join(BUCKETED);

	scan.batched(Stage::Library, LIBRARY, &play::counted)
		.and_then(|partial| {
			scan.bucketed(&into, Stage::Compact, &|bucket| {
				format!(
					"
select user_id, mbid, least(sum(plays), {ceiling})::usmallint as plays
from read_parquet('{partial}/*.parquet')
where user_id % {BUCKET} = {bucket}
group by 1, 2
",
					ceiling = play::CEILING,
					partial = partial.display()
				)
			})
		})
		.map(|()| into)
}

pub(super) fn read(library: &Path) -> String {
	format!(
		"read_parquet('{library}/*.parquet')",
		library = library.display()
	)
}

pub(super) fn read_bucket(library: &Path, bucket: u32) -> String {
	format!(
		"read_parquet('{shard}')",
		shard = library.join(index::layout::shard(bucket)).display()
	)
}
