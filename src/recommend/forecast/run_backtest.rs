use std::{io::Write, path::Path};

use super::{
	super::local::Local,
	fit::{calibrated, paired},
	prepare::prepare,
};

pub(in crate::recommend) fn backtest(
	local: &Local,
	island_log: &Path,
	root: &Path,
	out: &mut dyn Write,
) -> miette::Result<()> {
	let db = &local.index.db;
	prepare(db, &local.entry, false)?;
	let (calibration, point) = calibrated(db, &local.entry, island_log, root)?;

	super::backtest::print(&paired(&point), calibration, out)
}
