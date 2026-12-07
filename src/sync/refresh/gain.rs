use std::sync::{Mutex, PoisonError};

use listen_process::Run;

use crate::{declaration::Entry, library::recording::path_in};

use super::{
	super::{gain, said::said},
	Walk,
};

pub(in crate::sync) fn run(
	list: &[Entry],
	run: &dyn Run,
	walk: &mut Walk<'_>,
) -> miette::Result<()> {
	let existing = list
		.iter()
		.map(|entry| path_in(walk.recording_dir, entry.source))
		.filter(|path| path.exists())
		.collect::<Vec<_>>();

	walk.start(existing.len());

	let error_list = Mutex::new(vec![]);

	gain::each(run, existing, |status| {
		if let Err(error) = status {
			error_list
				.lock()
				.unwrap_or_else(PoisonError::into_inner)
				.push(error);
		}
		walk.bar.inc(1);
	});

	walk.bar.finish();

	said(
		&error_list
			.into_inner()
			.unwrap_or_else(PoisonError::into_inner),
		walk.err,
	)
}
