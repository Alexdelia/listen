use std::{io::Write, path::Path};

use indicatif::ProgressBar;

pub(in crate::sync) struct Walk<'part> {
	pub bar: &'part ProgressBar,
	pub err: &'part mut (dyn Write + Send),
	pub recording_dir: &'part Path,
}

impl Walk<'_> {
	pub(super) fn start(&self, count: usize) {
		self.bar
			.set_length(u64::try_from(count).unwrap_or_default());
		self.bar.tick();
	}
}
