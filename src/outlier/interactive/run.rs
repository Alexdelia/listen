use listen_process::Run;
use miette::IntoDiagnostic as _;

use crate::{
	outlier::{analyze::Analysis, render},
	place::Place,
};

use super::{desk::Desk, play::Player, review::review};

pub(in crate::outlier) fn run(
	desk: &mut Desk<'_>,
	process: &dyn Run,
	place: &Place<'_>,
	analysis: &Analysis,
	username: &str,
) -> miette::Result<()> {
	render::matched(desk.out, analysis)?;
	render::median(desk.out, analysis)?;
	render::outlier_header(desk.out, analysis.outlier.len())?;

	if analysis.outlier.is_empty() {
		writeln!(desk.out, "none").into_diagnostic()?;
	}

	let mut player = Player::new(process, place.recording);
	for record in analysis.outlier.iter().filter(|record| record.listen > 0) {
		if review(desk, place, record, &mut player)?.is_break() {
			return Ok(());
		}
	}

	render::undeclared(
		desk.out,
		desk.err,
		place.cache,
		&analysis.undeclared,
		username,
	)
}
