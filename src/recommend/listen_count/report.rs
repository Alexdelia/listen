use std::io::Write;

use miette::IntoDiagnostic as _;
use serde::Serialize;

use crate::args::RecommendSort;

use super::render;

#[derive(Serialize)]
pub(in crate::recommend) struct Report {
	pub artist: String,
	pub dated: usize,
	pub ranked: usize,
	pub recording: usize,
	pub sort: RecommendSort,
}

impl Report {
	pub(in crate::recommend) fn print(&self, out: &mut dyn Write) -> miette::Result<()> {
		writeln!(out, "{}", render::header(self)).into_diagnostic()
	}
}
