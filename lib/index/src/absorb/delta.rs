use std::{fs, io::Write, path::Path};

use miette::{IntoDiagnostic as _, WrapErr as _};

use super::{
	super::{dump::Incremental, play, query, shard},
	work::{self, ARTIST, LIBRARY},
};

pub(super) fn fold(
	db: &duckdb::Connection,
	work: &Path,
	incremental: &Incremental,
	keep: bool,
	err: &mut dyn Write,
) -> miette::Result<()> {
	let Some(held) = shard::held(&incremental.dir)? else {
		return Ok(());
	};
	let shard = shard::quoted(&held.path);

	kept(
		db,
		work,
		LIBRARY,
		&incremental.name,
		&play::counted(&shard),
		keep,
		err,
	)?;
	kept(
		db,
		work,
		ARTIST,
		&incremental.name,
		&artist(&shard),
		keep,
		err,
	)
}

fn kept(
	db: &duckdb::Connection,
	work: &Path,
	of: &str,
	name: &str,
	select: &str,
	keep: bool,
	err: &mut dyn Write,
) -> miette::Result<()> {
	let dir = work::delta(work, of);
	fs::create_dir_all(&dir)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot create {}", dir.display()))?;

	let into = dir.join(format!("{name}.parquet"));

	if query::done(db, &into) {
		return Ok(());
	}

	query::copy(db, &into, select, keep, err)
}

fn artist(shard: &str) -> String {
	format!(
		"
select distinct
	l.recording_mbid::uuid as mbid,
	unnest(l.artist_credit_mbids)::uuid as artist_mbid
from read_parquet({shard}) l
where l.recording_mbid is not null and l.artist_credit_mbids is not null
"
	)
}
