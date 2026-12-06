use std::{io::Write, path::Path};

use duckdb::Connection;
use miette::IntoDiagnostic as _;

use super::super::super::{literal::literal, partial};

const ARTIST_COLUMN: &str = "['id','gid']";
const LINK_COLUMN: &str = "['id','link','entity0','entity1']";
const READ: &str = r"delim='\t', header=false, quote='', escape='', nullstr='\N', all_varchar=true";

pub(super) fn load(
	table: &Path,
	link: &Path,
	keep: bool,
	err: &mut dyn Write,
) -> miette::Result<()> {
	Connection::open_in_memory()
		.into_diagnostic()
		.map_or_else(Err, |db| {
			partial::write(link, keep, err, |writing| relate(&db, table, writing))
		})
}

fn relate(db: &Connection, table: &Path, into: &Path) -> miette::Result<()> {
	db.execute_batch(&format!(
		"
copy (
	with artist as (
		select id, gid from read_csv({artist}, {READ}, names={ARTIST_COLUMN})
	),
	link as (
		select entity0, entity1 from read_csv({link}, {READ}, names={LINK_COLUMN})
	),
	edge as (
		select a.gid::uuid as artist_mbid, b.gid::uuid as related_mbid
		from link l
		join artist a on a.id = l.entity0
		join artist b on b.id = l.entity1
	)
	select artist_mbid, related_mbid from edge
	union
	select related_mbid, artist_mbid from edge
) to {into} (format parquet, compression zstd);
",
		artist = literal(&format!("{}/artist", table.display())),
		link = literal(&format!("{}/l_artist_artist", table.display())),
		into = literal(&into.to_string_lossy())
	))
	.into_diagnostic()
}
