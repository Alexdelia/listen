use std::{
	io::Write,
	sync::{Arc, Mutex, PoisonError},
};

use miette::IntoDiagnostic as _;
use musicbrainz_rs::entity::recording::Recording;

use crate::r#match::{Pending, Suggest};

#[derive(Default)]
pub(in crate::r#match) struct Suggested {
	pub ending_list: Arc<Mutex<Vec<&'static str>>>,
	pub said: Option<&'static str>,
	pub url_list: Mutex<Vec<Option<String>>>,
}

struct Listened {
	attached: bool,
	ending_list: Arc<Mutex<Vec<&'static str>>>,
	said: Option<&'static str>,
}

impl Suggested {
	pub(in crate::r#match) fn ended(&self) -> Vec<&'static str> {
		self.ending_list
			.lock()
			.unwrap_or_else(PoisonError::into_inner)
			.clone()
	}

	pub(in crate::r#match) fn taken(&self) -> Vec<Option<String>> {
		self.url_list
			.lock()
			.unwrap_or_else(PoisonError::into_inner)
			.drain(..)
			.collect()
	}
}

impl Suggest for Suggested {
	fn start(&self, _recording: &Recording, url: Option<&str>) -> Box<dyn Pending + '_> {
		self.url_list
			.lock()
			.unwrap_or_else(PoisonError::into_inner)
			.push(url.map(str::to_owned));

		Box::new(Listened {
			attached: false,
			ending_list: Arc::clone(&self.ending_list),
			said: self.said,
		})
	}
}

impl Listened {
	fn ended(&self, how: &'static str) {
		self.ending_list
			.lock()
			.unwrap_or_else(PoisonError::into_inner)
			.push(how);
	}
}

impl Pending for Listened {
	fn attach(
		mut self: Box<Self>,
		out: &mut dyn Write,
		_err: &mut dyn Write,
	) -> miette::Result<()> {
		self.attached = true;
		self.ended("attached");

		self.said
			.map_or(Ok(()), |said| writeln!(out, "{said}").into_diagnostic())
	}
}

impl Drop for Listened {
	fn drop(&mut self) {
		if !self.attached {
			self.ended("dropped");
		}
	}
}
