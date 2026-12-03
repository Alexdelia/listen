use std::{
	io::Write,
	sync::{Mutex, MutexGuard, PoisonError},
};

use indicatif::{MultiProgress, ProgressBar};
use miette::IntoDiagnostic as _;

static SCREEN: Mutex<Screen> = Mutex::new(Screen {
	board: None,
	showing: 0,
});

struct Screen {
	board: Option<MultiProgress>,
	showing: usize,
}

pub(super) fn shown(bar: ProgressBar) -> ProgressBar {
	let mut screen = held();
	screen.showing = screen.showing.saturating_add(1);

	screen.board.get_or_insert_with(MultiProgress::new).add(bar)
}

pub(crate) fn ended(bar: &ProgressBar) {
	if bar.is_finished() {
		return;
	}

	bar.disable_steady_tick();
	bar.finish();

	let mut screen = held();
	screen.showing = screen.showing.saturating_sub(1);

	if screen.showing == 0 {
		drop(screen.board.take());
	}
}

pub(crate) fn say(err: &mut dyn Write, line: impl AsRef<str>) -> miette::Result<()> {
	suspended(|| writeln!(err, "{}", line.as_ref())).into_diagnostic()
}

pub(super) fn suspended<T>(work: impl FnOnce() -> T) -> T {
	match showing() {
		Some(board) => board.suspend(work),
		None => work(),
	}
}

fn held() -> MutexGuard<'static, Screen> {
	SCREEN.lock().unwrap_or_else(PoisonError::into_inner)
}

fn showing() -> Option<MultiProgress> {
	let screen = held();

	if screen.showing == 0 {
		return None;
	}

	screen.board.clone()
}
