use std::{io::Write, path::Path};

use console::style;
use listen_index as index;
use miette::IntoDiagnostic as _;
use serde::Serialize;

use crate::format::{self, genre_list};

use super::{
	found::Found, report_index, report_island::Island, report_library::Library,
	report_tuning::Tuning, round::Round, round_print, score, seed,
};

#[derive(Serialize)]
pub(in crate::recommend) struct Report {
	#[serde(skip)]
	index: index::Meta,
	island: Vec<Island>,
	library: Library,
	mode: Mode,
	round: Vec<Round>,
	tuning: Tuning,
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Mode {
	Detected,
	Pinned,
	Requested,
}

pub(super) struct Run<'run> {
	pub granularity: f64,
	pub library: &'run seed::Library,
	pub meta: &'run index::Meta,
	pub mode: Mode,
	pub tuning: score::Tuning,
}

impl Report {
	fn describe(&self, out: &mut dyn Write) -> miette::Result<()> {
		if self.island.is_empty() {
			return writeln!(out, "{}", style("no island has a candidate").yellow())
				.into_diagnostic();
		}

		let width = self
			.island
			.iter()
			.map(|island| genre_list::width(&island.name))
			.max()
			.unwrap_or_default();

		for island in &self.island {
			writeln!(
				out,
				"{}{} {:.2} {}  {:.2} {:>4} {} {:>4} {}",
				genre_list::text(&island.name),
				genre_list::pad(&island.name, width),
				style(island.promise).yellow(),
				style("promise").yellow().dim(),
				format::q_f32_style(island.quality)
					.dim()
					.apply_to(island.quality),
				style(island.cohort.size).cyan(),
				style("user").cyan().dim(),
				style(island.seed.len()).green(),
				style("seed").green().dim(),
			)
			.into_diagnostic()?;
		}

		Ok(())
	}

	pub(in crate::recommend) fn labelled(self, recording: &Path) -> Self {
		Self {
			island: self
				.island
				.into_iter()
				.map(|island| island.labelled(recording))
				.collect(),
			..self
		}
	}

	pub(in crate::recommend) fn print(&self, out: &mut dyn Write) -> miette::Result<()> {
		for line in report_index::line(&self.index, &self.library) {
			writeln!(out, "{line}").into_diagnostic()?;
		}
		writeln!(out).into_diagnostic()?;

		round_print::print(&self.round, out)?;

		self.describe(out)
	}
}

pub(super) fn of(run: &Run<'_>, found: &Found, round: Vec<Round>) -> Report {
	Report {
		index: run.meta.clone(),
		island: found
			.island
			.iter()
			.zip(&found.cohort)
			.zip(&found.candidate)
			.map(|((island, member), candidate)| Island::of(island, member, candidate, run.library))
			.collect(),
		library: Library::of(run.library),
		mode: run.mode,
		round,
		tuning: Tuning::of(run.tuning, run.granularity),
	}
}
