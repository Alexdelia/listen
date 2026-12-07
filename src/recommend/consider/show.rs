use std::io::Write;

use miette::IntoDiagnostic as _;

use crate::recommend::recommendation::Recommendation;

use super::{reader::Reader, render::render};

pub(super) fn show(
	out: &mut dyn Write,
	index: usize,
	recommendation: Recommendation,
	reader: &Reader<'_>,
) -> miette::Result<()> {
	writeln!(out, "\n{}", render(index, recommendation, reader)).into_diagnostic()
}
