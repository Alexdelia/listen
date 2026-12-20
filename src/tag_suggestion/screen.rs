use std::sync::{Mutex, MutexGuard, PoisonError};

use console::Term;
use indicatif::{ProgressBar, ProgressDrawTarget};

use crate::draw_target::draw_target;

type Visible = Box<dyn Fn() -> ProgressDrawTarget + Send + Sync>;

pub(in crate::tag_suggestion) struct Screen {
	shown: Mutex<Shown>,
	visible: Visible,
}

struct Shown {
	attached: bool,
	bar: Option<ProgressBar>,
}

impl Screen {
	pub(in crate::tag_suggestion) fn attach(&self) {
		let mut shown = self.lock();
		shown.attached = true;
		let kept = shown.bar.take();
		drop(shown);
		if let Some(bar) = kept.filter(|bar| !bar.is_finished()) {
			bar.set_draw_target((self.visible)());
		}
	}

	pub(in crate::tag_suggestion) fn attached(term: &Term) -> Self {
		Self::new(on(term), true)
	}

	pub(in crate::tag_suggestion) fn bar(
		&self,
		make: impl FnOnce(ProgressDrawTarget) -> miette::Result<ProgressBar>,
	) -> miette::Result<ProgressBar> {
		let mut shown = self.lock();
		if shown.attached {
			drop(shown);
			return make((self.visible)());
		}
		let hidden = make(ProgressDrawTarget::hidden());
		shown.bar = hidden.as_ref().ok().cloned();
		drop(shown);

		hidden
	}

	pub(in crate::tag_suggestion) fn detached(term: &Term) -> Self {
		Self::new(on(term), false)
	}

	fn lock(&self) -> MutexGuard<'_, Shown> {
		self.shown.lock().unwrap_or_else(PoisonError::into_inner)
	}

	pub(in crate::tag_suggestion) fn new(visible: Visible, attached: bool) -> Self {
		Self {
			shown: Mutex::new(Shown {
				attached,
				bar: None,
			}),
			visible,
		}
	}
}

fn on(term: &Term) -> Visible {
	let owned = term.clone();

	Box::new(move || draw_target(&owned))
}
