use std::io::Write;

use crate::outlier::{analyze::Analysis, place::Place};

use super::{
	record::outlier,
	summary::{matched, median},
	undeclared::undeclared,
};

pub(in crate::outlier) fn render(
	out: &mut dyn Write,
	err: &mut dyn Write,
	analysis: &Analysis,
	place: &Place<'_>,
	username: &str,
) -> miette::Result<()> {
	matched(out, analysis)?;
	median(out, analysis)?;
	outlier(out, &analysis.outlier, place.recording)?;
	undeclared(out, err, place.cache, &analysis.undeclared, username)
}
