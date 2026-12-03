use std::path::Path;

use miette::IntoDiagnostic as _;

use super::{
	layout::{
		ARTIST_LINK, RECORDING, RECORDING_ARTIST, RECORDING_LISTENER, USER_LISTEN, USER_STAT,
	},
	meta::{self, Meta},
	session,
};

#[derive(Debug)]
pub struct Index {
	pub db: duckdb::Connection,
	pub meta: Meta,
}

pub(crate) fn open(dir: &Path) -> miette::Result<Index> {
	let meta = meta::read(dir)?;
	let db = session::of(dir)?;

	db.execute_batch(&format!(
		"
create view recording as select * from read_parquet('{dir}/{RECORDING}');
create view recording_artist as select * from read_parquet('{dir}/{RECORDING_ARTIST}');
create view recording_listener as select * from read_parquet('{dir}/{RECORDING_LISTENER}');
create view user_listen as select * from read_parquet('{dir}/{USER_LISTEN}/*.parquet');
create view user_stat as select * from read_parquet('{dir}/{USER_STAT}');
create view artist_link as select * from read_parquet('{dir}/{ARTIST_LINK}');
",
		dir = dir.display()
	))
	.into_diagnostic()?;

	Ok(Index { db, meta })
}
