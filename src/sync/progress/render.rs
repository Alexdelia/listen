use std::io::Write;

use async_std::channel::Receiver;
use indicatif::ProgressDrawTarget;
use miette::IntoDiagnostic as _;

use crate::sync::{channel::Status, said::said};

use super::{board::Board, count::Count};

pub(in crate::sync) fn render(
	total: Count,
	rx: &Receiver<Status>,
	target: ProgressDrawTarget,
	err: &mut dyn Write,
) -> miette::Result<()> {
	Board::new(total, target).map_or_else(Err, |board| drained(&board, rx, err))
}

fn drained(board: &Board, rx: &Receiver<Status>, err: &mut dyn Write) -> miette::Result<()> {
	let mut error_list = Vec::new();

	while let Ok(status) = rx.recv_blocking() {
		board.moved(&status.action);

		if let Err(error) = status.status {
			let shown = format!("{error:?}");
			board
				.suspend(|| writeln!(err, "{shown}\n"))
				.into_diagnostic()?;
			error_list.push(error);
		}
	}

	board.finished();

	if error_list.is_empty() {
		return Ok(());
	}

	said(&error_list, err)?;
	write!(err, "\n\n\n").into_diagnostic()
}
