use std::path::Path;

use console::style;
use listen_terminal::Complaint;

use super::{
	index::{
		self,
		layout::{RECORDING_LISTENER, USER_LISTEN},
	},
	progress, query,
};

pub(super) fn counted(holding: &Path) -> String {
	format!(
		r"
select recording_id, count(*)::uinteger as listener, sum(plays)::ubigint as plays
from read_parquet('{listen}/*.parquet')
group by 1
",
		listen = holding.join(USER_LISTEN).display()
	)
}

pub(super) fn derive(dir: &Path) -> miette::Result<()> {
	if !index::predates_listener(dir) {
		return Ok(());
	}

	progress::say(
		&mut Complaint,
		style("index predates the listener count, counted from the listen it holds")
			.dim()
			.to_string(),
	)?;

	let db = index::session::of(dir)?;

	query::copy(&db, &dir.join(RECORDING_LISTENER), &counted(dir))
}
