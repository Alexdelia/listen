use crate::{args::IslandArg, declaration::value};

use super::{
	super::{
		feed::{self, Fed},
		local::Local,
		log::Log,
	},
	diversify,
	fit::calibrated,
	pick::picked,
	pool::POOL,
	predict::{self, Scored},
	prepare::prepare,
	report,
};

pub(in crate::recommend) fn feed(local: &Local, arg: &IslandArg, log: Log) -> miette::Result<Fed> {
	let db = &local.index.db;
	prepare(db, &local.entry, arg.allow_known_artist)?;
	let (calibration, point) = calibrated(db, &local.entry)?;

	let mut judged: Vec<(f32, Scored)> = predict::candidates(db)?
		.into_iter()
		.map(|scored| (calibration.expected(scored.raw), scored))
		.collect();
	judged.sort_by(|a, b| b.0.total_cmp(&a.0));

	let gate = f32::from(value::NEUTRAL);
	let passing = judged
		.iter()
		.take_while(|(expected, _)| *expected >= gate)
		.count();

	let report = report::of(
		calibration,
		&point,
		arg.allow_known_artist,
		&judged,
		passing,
	);

	judged.truncate(passing.min(POOL));
	let pick = picked(db, judged)?;

	Ok(Fed {
		feed: Box::new(diversify::stream(pick, arg.allow_known_artist, log)),
		report: feed::Report::Forecast(report),
	})
}
