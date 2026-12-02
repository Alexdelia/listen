use crate::declaration::{Entry, Q};

use super::{super::island, calibrate::Calibration, log, predict, predict::Point, rated};

pub(super) fn calibrated(
	db: &duckdb::Connection,
	entry: &[Entry],
) -> miette::Result<(Calibration, Vec<Point>)> {
	let rated = rated::of(entry, &[island::log_path()?, log::path()?])?;
	let point = predict::rated(db, &rated)?;

	Ok((Calibration::fit(&paired(&point)), point))
}

pub(super) fn paired(point: &[Point]) -> Vec<(Q, f32)> {
	point.iter().map(|point| (point.q, point.raw)).collect()
}
