use std::{
	collections::HashSet,
	io::Write,
	path::PathBuf,
	sync::Arc,
	thread::{self, JoinHandle},
};

use listen_process::Halt;
use miette::miette;

use crate::{declaration::Source, r#match::Pending, prefetch::Prefetch};

use super::{
	finished::finished,
	heard::{Heard, heard},
	hearing::Hearing,
	screen::Screen,
	settled::Settled,
	suggester::Suggester,
	warned::warned,
};

const NAME: &str = "tag suggestion";

pub(super) struct Job<'suggester> {
	cache_root: PathBuf,
	carried: HashSet<String>,
	halt: Halt,
	screen: Arc<Screen>,
	source: Source,
	suggester: &'suggester Suggester<'suggester>,
	thread: Option<JoinHandle<miette::Result<Heard>>>,
}

impl Job<'_> {
	fn joined(&mut self) -> Option<miette::Result<Heard>> {
		self.thread.take().map(|thread| {
			thread
				.join()
				.unwrap_or_else(|_panic| Err(miette!("the {NAME} thread panicked")))
		})
	}
}

impl Pending for Job<'_> {
	fn attach(mut self: Box<Self>, out: &mut dyn Write, err: &mut dyn Write) -> miette::Result<()> {
		self.screen.attach();
		let Some(joined) = self.joined() else {
			return Ok(());
		};

		let shown = joined.and_then(|heard| {
			finished(
				self.suggester,
				&self.cache_root,
				self.source,
				&self.carried,
				heard,
				out,
				err,
			)
		});

		match shown {
			Ok(()) => Ok(()),
			Err(failure) => warned(err, &failure),
		}
	}
}

impl Drop for Job<'_> {
	fn drop(&mut self) {
		if self.thread.is_none() {
			return;
		}

		self.halt.halt();
		drop(self.joined());
		drop(Prefetch::in_cache(&self.cache_root).discard(self.source));
	}
}

pub(super) fn start<'suggester>(
	suggester: &'suggester Suggester<'suggester>,
	hearing: Hearing,
) -> Box<dyn Pending + 'suggester> {
	let cache_root = hearing.cache_root.clone();
	let carried = hearing.carried.clone();
	let halt = hearing.halt.clone();
	let screen = Arc::clone(&hearing.screen);
	let source = hearing.source;

	match thread::Builder::new()
		.name(NAME.to_owned())
		.spawn(move || heard(&hearing))
	{
		Ok(thread) => Box::new(Job {
			cache_root,
			carried,
			halt,
			screen,
			source,
			suggester,
			thread: Some(thread),
		}),
		Err(error) => Box::new(Settled::Failed(miette!(
			"cannot start the {NAME} thread\n{error}"
		))),
	}
}
