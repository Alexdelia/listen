use std::path::Path;

use listen_terminal::{Complaint, Screen};

use crate::outlier::{analyze::Analysis, render};

use super::{play::Player, review::review};

pub(in crate::outlier) fn run(
	analysis: &Analysis,
	path: &Path,
	username: &str,
) -> miette::Result<()> {
	render::matched(&mut Screen, analysis)?;
	render::median(&mut Screen, analysis)?;
	render::outlier_header(&mut Screen, analysis.outlier.len())?;

	if analysis.outlier.is_empty() {
		println!("none");
	}

	let mut player = Player::new();
	for record in analysis.outlier.iter().filter(|record| record.listen > 0) {
		if review(record, path, &mut player)?.is_break() {
			return Ok(());
		}
	}

	render::undeclared(
		&mut Screen,
		&mut Complaint,
		&listen_cache::root()?,
		&analysis.undeclared,
		username,
	)?;

	Ok(())
}
