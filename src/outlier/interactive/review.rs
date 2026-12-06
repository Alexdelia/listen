use std::ops::ControlFlow;

use miette::IntoDiagnostic as _;

use crate::{
	format,
	outlier::{analyze::Record, render},
	place::Place,
};

use super::{
	answer::{Answer, ask},
	apply,
	desk::Desk,
	play::Player,
};

pub(super) fn review(
	desk: &mut Desk<'_>,
	place: &Place<'_>,
	record: &Record,
	player: &mut Player<'_>,
) -> miette::Result<ControlFlow<()>> {
	loop {
		render::line(desk.out, record, place.recording)?;

		match ask(desk.term, record)? {
			Answer::Quit => return Ok(ControlFlow::Break(())),
			Answer::Skip => return Ok(ControlFlow::Continue(())),
			Answer::Apply(quality) => {
				apply::set_q(place.declaration, record.mbid, quality)?;
				writeln!(
					desk.out,
					"{}",
					format::q_style(quality)
						.bold()
						.apply_to(format!("q{quality}"))
				)
				.into_diagnostic()?;
				return Ok(ControlFlow::Continue(()));
			}
			Answer::Play => played(desk, player, record)?,
		}
	}
}

fn played(desk: &mut Desk<'_>, player: &mut Player<'_>, record: &Record) -> miette::Result<()> {
	let Err(failure) = player.play(record.mbid) else {
		return Ok(());
	};
	let shown = format!("{failure:?}");

	writeln!(desk.err, "{shown}").into_diagnostic()
}
