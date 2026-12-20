use std::{
	collections::HashSet,
	io::Write,
	path::PathBuf,
	sync::{
		Arc,
		mpsc::{self, Receiver},
	},
	thread,
};

use listen_process::Halt;
use miette::miette;

use crate::{declaration::Source, r#match::Pending, prefetch::Prefetch};

use super::{
	finished::finished,
	heard::{Heard, heard},
	hearing::Hearing,
	screen::Screen,
	suggester::Suggester,
	warned::warned,
};

const NAME: &str = "tag suggestion";

pub(super) struct Job<'suggester> {
	attached: bool,
	cache_root: PathBuf,
	carried: HashSet<String>,
	halt: Halt,
	heard: Receiver<miette::Result<Heard>>,
	screen: Arc<Screen>,
	source: Source,
	suggester: &'suggester Suggester<'suggester>,
}

impl Job<'_> {
	fn waited(&self) -> miette::Result<Heard> {
		self.heard
			.recv()
			.unwrap_or_else(|_stopped| Err(miette!("the {NAME} thread stopped before it finished")))
	}
}

impl Pending for Job<'_> {
	fn attach(mut self: Box<Self>, out: &mut dyn Write, err: &mut dyn Write) -> miette::Result<()> {
		self.attached = true;
		self.screen.attach();

		let shown = self.waited().and_then(|heard| {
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
		if self.attached {
			return;
		}

		self.halt.halt();
		drop(self.waited());
		drop(Prefetch::in_cache(&self.cache_root).discard(self.source));
	}
}

pub(super) fn start<'suggester>(
	suggester: &'suggester Suggester<'suggester>,
	hearing: Hearing,
) -> Box<dyn Pending + 'suggester> {
	let (told, heard_back) = mpsc::channel();
	let job = Job {
		attached: false,
		cache_root: hearing.cache_root.clone(),
		carried: hearing.carried.clone(),
		halt: hearing.halt.clone(),
		heard: heard_back,
		screen: Arc::clone(&hearing.screen),
		source: hearing.source,
		suggester,
	};

	drop(
		thread::Builder::new()
			.name(NAME.to_owned())
			.spawn(move || drop(told.send(heard(&hearing)))),
	);

	Box::new(job)
}
