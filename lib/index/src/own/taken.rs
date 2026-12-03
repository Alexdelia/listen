use std::io::Write;

use crate::dump::Incremental;

use super::{
	Fold, Gap,
	notice::{already_counted, out_of_reach, stays_out, window_unstamped},
	reach, scan, stamped,
};

pub(super) fn taken(
	db: &duckdb::Connection,
	incremental: &Incremental,
	own: u32,
	reached: &str,
	err: &mut dyn Write,
) -> miette::Result<Fold> {
	if !stamped(&incremental.start) || !stamped(&incremental.end) {
		window_unstamped(err, &incremental.name)?;
		return Ok(untouched(incremental, reached));
	}

	if reach::behind(reached, &incremental.start) {
		return skipped(incremental, reached, err);
	}

	let mut gap = Vec::new();

	if reach::lost(reached, &incremental.start) {
		out_of_reach(err, reached, &incremental.start)?;
		gap.push(missed(reached, &incremental.start));
	}

	let scanned = scan::of(db, &incremental.dir, own)?;

	Ok(Fold {
		reached: incremental.end.clone(),
		through: incremental.number,
		covered: scanned.covered,
		play: scanned.play,
		gap,
	})
}

fn skipped(incremental: &Incremental, reached: &str, err: &mut dyn Write) -> miette::Result<Fold> {
	already_counted(err, &incremental.name)?;

	if !reach::lost(reached, &incremental.end) {
		return Ok(untouched(incremental, reached));
	}

	stays_out(err, reached, &incremental.end)?;

	Ok(Fold {
		reached: incremental.end.clone(),
		through: incremental.number,
		covered: 0,
		play: Vec::new(),
		gap: vec![missed(reached, &incremental.end)],
	})
}

fn untouched(incremental: &Incremental, reached: &str) -> Fold {
	Fold {
		reached: reached.to_owned(),
		through: incremental.number,
		covered: 0,
		play: Vec::new(),
		gap: Vec::new(),
	}
}

fn missed(reached: &str, to: &str) -> Gap {
	Gap {
		from: reached.to_owned(),
		to: to.to_owned(),
	}
}
