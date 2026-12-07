use std::path::Path;

use listen_clock::Clock;

use crate::{dump::Listen, index::Meta, today::today};

use super::{pool::Pool, scan::Scan};

pub(super) fn of(
	scan: &Scan<'_>,
	clock: &dyn Clock,
	dump: &Listen,
	pool: &Pool,
	recording: &Path,
	row: u64,
) -> miette::Result<Meta> {
	scan.count(&pool.path).map_or_else(Err, |user| {
		scan.count(recording).map(|held| Meta {
			absorbed: 0,
			built: today(clock),
			dump: dump.name.clone(),
			gap: Vec::new(),
			own: Some(pool.own),
			reached: None,
			recording: held,
			through: None,
			user,
			user_listen: row,
		})
	})
}
