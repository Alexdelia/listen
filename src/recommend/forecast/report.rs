use console::style;
use serde::Serialize;

use crate::{
	declaration::{Q, Source, value},
	format::human_readable_number,
};

use super::{
	super::labelled::Labelled,
	calibrate::Calibration,
	diversify::DIVERSITY,
	pool::POOL,
	predict::{MIN_SUPPORT, NEUTRAL_PRIOR, Point, Scored},
	preference::ONE_PLAY,
};

#[derive(Serialize)]
pub(in crate::recommend) struct Report {
	tuning: Tuning,
	calibration: Calibration,
	rated: Vec<Rated>,
	pub(super) candidate: usize,
	gate: f32,
	pub(super) passing: usize,
	pub(super) pool: usize,
	pub(super) best_rejected: Option<Rejected>,
}

#[derive(Serialize)]
struct Tuning {
	one_play: f32,
	diversity: f32,
	min_support: u32,
	neutral_prior: f32,
	pool: usize,
	allow_known_artist: bool,
}

#[derive(Serialize)]
struct Rated {
	#[serde(flatten)]
	recording: Labelled,
	q: Q,
	raw: f32,
}

#[derive(Serialize)]
pub(super) struct Rejected {
	pub(super) mbid: Source,
	expected: f32,
}

pub(super) fn of(
	calibration: Calibration,
	point: &[Point],
	allow_known_artist: bool,
	judged: &[(f32, Scored)],
	passing: usize,
) -> Report {
	Report {
		tuning: Tuning {
			one_play: ONE_PLAY,
			diversity: DIVERSITY,
			min_support: MIN_SUPPORT,
			neutral_prior: NEUTRAL_PRIOR,
			pool: POOL,
			allow_known_artist,
		},
		calibration,
		rated: point
			.iter()
			.map(|point| Rated {
				recording: Labelled(point.mbid),
				q: point.q,
				raw: point.raw,
			})
			.collect(),
		candidate: judged.len(),
		gate: f32::from(value::NEUTRAL),
		passing,
		pool: passing.min(POOL),
		best_rejected: (passing == 0).then(|| judged.first()).flatten().map(
			|(expected, scored)| Rejected {
				mbid: scored.mbid,
				expected: *expected,
			},
		),
	}
}

impl Report {
	pub(in crate::recommend) fn print(&self) {
		if self.passing > 0 {
			println!(
				"{} {} {} {total} {}",
				style("forecast").bold(),
				style(&self.passing).yellow(),
				style("of").dim(),
				style(format!(
					"candidates reach q1 ({calibration})",
					calibration = self.calibration
				))
				.dim(),
				total =
					human_readable_number::text(u64::try_from(self.candidate).unwrap_or(u64::MAX))
			);
			return;
		}

		match &self.best_rejected {
			Some(best) => println!(
				"{}{} {expected:.0} {}",
				style("no candidate reaches q1").yellow(),
				style(", best").dim(),
				style(&best.mbid).bold(),
				expected = best.expected
			),
			None => println!("{}", style("no candidate at all").yellow()),
		}
	}
}
