use std::{
	io::Write,
	sync::{Mutex, PoisonError},
};

use miette::IntoDiagnostic as _;
use musicbrainz_rs::entity::recording::Recording;

use crate::r#match::Suggest;

#[derive(Default)]
pub(in crate::r#match) struct Suggested {
	pub said: Option<&'static str>,
	pub url_list: Mutex<Vec<Option<String>>>,
}

impl Suggested {
	pub(in crate::r#match) fn taken(&self) -> Vec<Option<String>> {
		self.url_list
			.lock()
			.unwrap_or_else(PoisonError::into_inner)
			.drain(..)
			.collect()
	}
}

impl Suggest for Suggested {
	fn suggest(
		&self,
		_recording: &Recording,
		url: Option<&str>,
		out: &mut dyn Write,
		_err: &mut dyn Write,
	) -> miette::Result<()> {
		self.url_list
			.lock()
			.unwrap_or_else(PoisonError::into_inner)
			.push(url.map(str::to_owned));

		self.said
			.map_or(Ok(()), |said| writeln!(out, "{said}").into_diagnostic())
	}
}
