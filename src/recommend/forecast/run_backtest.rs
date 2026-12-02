use super::{
	super::local::Local,
	fit::{calibrated, paired},
	prepare::prepare,
};

pub(in crate::recommend) fn backtest(local: &Local) -> miette::Result<()> {
	let db = &local.index.db;
	prepare(db, &local.entry, false)?;
	let (calibration, point) = calibrated(db, &local.entry)?;

	super::backtest::print(&paired(&point), calibration);

	Ok(())
}
