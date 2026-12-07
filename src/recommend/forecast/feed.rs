use std::{path::Path, sync::Arc};

use listen_clock::Clock;

use crate::{args::IslandArg, declaration::value};

use super::{
	super::{
		feed::{self, Fed},
		local::Local,
		log::Log,
	},
	calibrate::Calibration,
	diversify,
	fit::calibrated,
	pick::picked,
	pool::POOL,
	predict::{self, Scored},
	prepare::prepare,
	report,
};

pub(in crate::recommend) fn feed(
	local: &Local,
	arg: &IslandArg,
	log: Log,
	island_log: &Path,
	root: &Path,
	clock: Arc<dyn Clock>,
) -> miette::Result<Fed> {
	let db = &local.index.db;
	prepare(db, &local.entry, arg.allow_known_artist)?;
	let (calibration, point) = calibrated(db, &local.entry, island_log, root)?;

	predict::candidates(db).map_or_else(Err, |scored| {
		let mut ranked = judged(scored, calibration);
		let passing = passing(&ranked);
		let report = report::of(
			calibration,
			&point,
			arg.allow_known_artist,
			&ranked,
			passing,
		);

		ranked.truncate(passing.min(POOL));

		picked(db, ranked).map(|pick| Fed {
			feed: Box::new(diversify::stream(pick, arg.allow_known_artist, log, clock)),
			report: feed::Report::Forecast(report),
		})
	})
}

fn judged(scored: Vec<Scored>, calibration: Calibration) -> Vec<(f32, Scored)> {
	let mut ranked: Vec<(f32, Scored)> = scored
		.into_iter()
		.map(|each| (calibration.expected(each.raw), each))
		.collect();
	ranked.sort_by(|left, right| right.0.total_cmp(&left.0));

	ranked
}

fn passing(ranked: &[(f32, Scored)]) -> usize {
	let gate = f32::from(value::NEUTRAL);

	ranked
		.iter()
		.take_while(|&&(expected, _)| expected >= gate)
		.count()
}
