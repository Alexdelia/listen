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
	declared::table(db, entry)
		.map_or_else(Err, |()| preference::declare(db))
		.map_or_else(Err, |()| known_artist::declare(db, allow_known_artist))
		.map_or_else(Err, |()| predict::prepare(db))
}
