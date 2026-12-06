use std::path::Path;

use crate::declaration::{Entry, Quality};

use super::{calibrate::Calibration, log, predict, predict::Point, rated};

pub(super) fn calibrated(
	db: &duckdb::Connection,
	entry: &[Entry],
	island_log: &Path,
	root: &Path,
) -> miette::Result<(Calibration, Vec<Point>)> {
	rated::of(entry, &[island_log.to_path_buf(), log::path(root)])
		.map_or_else(Err, |rating| predict::rated(db, &rating))
		.map(|point| (Calibration::fit(&paired(&point)), point))
}

pub(super) fn paired(point: &[Point]) -> Vec<(Quality, f32)> {
	point.iter().map(|each| (each.quality, each.raw)).collect()
}
