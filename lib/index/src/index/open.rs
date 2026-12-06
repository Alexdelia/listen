use std::path::Path;

use miette::IntoDiagnostic as _;

use crate::literal::literal;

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
create view recording as select * from read_parquet({recording});
create view recording_artist as select * from read_parquet({recording_artist});
create view recording_listener as select * from read_parquet({recording_listener});
create view user_listen as select * from read_parquet({user_listen});
create view user_stat as select * from read_parquet({user_stat});
create view artist_link as select * from read_parquet({artist_link});
",
		recording = part(dir, RECORDING),
		recording_artist = part(dir, RECORDING_ARTIST),
		recording_listener = part(dir, RECORDING_LISTENER),
		user_listen = part(dir, &format!("{USER_LISTEN}/*.parquet")),
		user_stat = part(dir, USER_STAT),
		artist_link = part(dir, ARTIST_LINK)
	))
	.into_diagnostic()?;

	Ok(Index { db, meta })
}

fn part(dir: &Path, name: &str) -> String {
	literal(&format!("{}/{name}", dir.display()))
}
