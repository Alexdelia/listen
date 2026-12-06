use std::{io::Write, path::Path};

use console::style;
use miette::IntoDiagnostic as _;
use serde::Serialize;

use crate::{
	declaration::{Quality, Source, value},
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
	best_rejected: Option<Rejected>,
	calibration: Calibration,
	candidate: usize,
	gate: f32,
	passing: usize,
	pool: usize,
	rated: Vec<Rated>,
	tuning: Tuning,
}

#[derive(Serialize)]
struct Rated {
	#[serde(rename = "q")]
	quality: Quality,
	raw: f32,
	#[serde(flatten)]
	recording: Labelled,
}

#[derive(Serialize)]
struct Rejected {
	expected: f32,
	mbid: Source,
}

#[derive(Serialize)]
struct Tuning {
	allow_known_artist: bool,
	diversity: f32,
	min_support: u32,
	neutral_prior: f32,
	one_play: f32,
	pool: usize,
}

impl Rated {
	fn labelled(self, recording: &Path) -> Self {
		Self {
			recording: self.recording.read(recording),
			..self
		}
	}
}

impl Report {
	pub(in crate::recommend) fn labelled(self, recording: &Path) -> Self {
		Self {
			rated: self
				.rated
				.into_iter()
				.map(|rated| rated.labelled(recording))
				.collect(),
			..self
		}
	}

	pub(in crate::recommend) fn print(&self, out: &mut dyn Write) -> miette::Result<()> {
		writeln!(out, "{}", self.summary()).into_diagnostic()
	}

	fn rejected(&self) -> String {
		self.best_rejected.as_ref().map_or_else(
			|| format!("{}", style("no candidate at all").yellow()),
			|best| {
				format!(
					"{}{} {expected:.0} {}",
					style("no candidate reaches q1").yellow(),
					style(", best").dim(),
					style(&best.mbid).bold(),
					expected = best.expected
				)
			},
		)
	}

	fn summary(&self) -> String {
		if self.passing == 0 {
			return self.rejected();
		}

		format!(
			"{} {} {} {total} {}",
			style("forecast").bold(),
			style(&self.passing).yellow(),
			style("of").dim(),
			style(format!(
				"candidates reach q1 ({calibration})",
				calibration = self.calibration
			))
			.dim(),
			total = human_readable_number::text(u64::try_from(self.candidate).unwrap_or(u64::MAX))
		)
	}
}

pub(super) fn of(
	calibration: Calibration,
	point: &[Point],
	allow_known_artist: bool,
	judged: &[(f32, Scored)],
	passing: usize,
) -> Report {
	Report {
		best_rejected: (passing == 0).then(|| judged.first()).flatten().map(
			|&(expected, scored)| Rejected {
				expected,
				mbid: scored.mbid,
			},
		),
		calibration,
		candidate: judged.len(),
		gate: f32::from(value::NEUTRAL),
		passing,
		pool: passing.min(POOL),
		rated: point
			.iter()
			.map(|each| Rated {
				quality: each.quality,
				raw: each.raw,
				recording: Labelled::new(each.mbid, None),
			})
			.collect(),
		tuning: Tuning {
			allow_known_artist,
			diversity: DIVERSITY,
			min_support: MIN_SUPPORT,
			neutral_prior: NEUTRAL_PRIOR,
			one_play: ONE_PLAY,
			pool: POOL,
		},
	}
}
