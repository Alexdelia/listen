use crate::declaration::Entry;

use super::{
	super::{declared, known_artist},
	predict, preference,
};

pub(super) fn prepare(
	db: &duckdb::Connection,
	entry: &[Entry],
	allow_known_artist: bool,
) -> miette::Result<()> {
	declared::table(db, entry)?;
	preference::declare(db)?;
	known_artist::declare(db, allow_known_artist)?;
	predict::prepare(db)?;

	Ok(())
}
