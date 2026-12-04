use std::{ops::ControlFlow, path::Path};

use listen_terminal::Screen;

use crate::{
	format,
	library::recording,
	outlier::{analyze::Record, render},
};

use super::{
	answer::{Answer, ask},
	apply,
	play::Player,
};

pub(super) fn review(
	record: &Record,
	path: &Path,
	player: &mut Player,
) -> miette::Result<ControlFlow<()>> {
	loop {
		render::line(&mut Screen, record, Path::new(recording::DIR))?;

		match ask(record)? {
			Answer::Quit => return Ok(ControlFlow::Break(())),
			Answer::Skip => return Ok(ControlFlow::Continue(())),
			Answer::Apply(q) => {
				apply::set_q(path, record.mbid, q)?;
				println!("{}", format::q_style(q).bold().apply_to(format!("q{q}")));
				return Ok(ControlFlow::Continue(()));
			}
			Answer::Play => {
				if let Err(e) = player.play(record.mbid) {
					eprintln!("{e:?}");
				}
			}
		}
	}
}
