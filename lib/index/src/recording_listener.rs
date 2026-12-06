use std::{io::Write, path::Path};

use console::style;

use super::{
	index::{
		self,
		layout::{RECORDING_LISTENER, USER_LISTEN},
	},
	literal::literal,
	progress, query,
};

pub(super) fn counted(holding: &Path) -> String {
	let listen = holding.join(USER_LISTEN);

	format!(
		"
select recording_id, count(*)::uinteger as listener, sum(plays)::ubigint as plays
from read_parquet({listen})
group by 1
",
		listen = literal(&format!("{}/*.parquet", listen.display()))
	)
}

pub(super) fn derive(dir: &Path, keep: bool, err: &mut dyn Write) -> miette::Result<()> {
	if !index::predates_listener(dir) {
		return Ok(());
	}

	progress::say(
		err,
		style("index predates the listener count, counted from the listen it holds")
			.dim()
			.to_string(),
	)?;

	let db = index::session::of(dir)?;

	query::copy(&db, &dir.join(RECORDING_LISTENER), &counted(dir), keep, err)
}
