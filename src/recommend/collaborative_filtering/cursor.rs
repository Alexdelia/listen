use std::collections::VecDeque;

use crate::recommend::{feed::Feed, recommendation::Recommendation, skip::Skip};

use super::payload::Page;

pub(super) struct Cursor<F> {
	fetch: F,
	offset: usize,
	drained: bool,
	buffer: VecDeque<Recommendation>,
}

impl<F> Cursor<F>
where
	F: FnMut(usize) -> miette::Result<Page>,
{
	pub(super) const fn new(fetch: F) -> Self {
		Self {
			fetch,
			offset: 0,
			drained: false,
			buffer: VecDeque::new(),
		}
	}
}

impl<F> Feed for Cursor<F>
where
	F: FnMut(usize) -> miette::Result<Page>,
{
	fn next(&mut self, _skip: &Skip) -> miette::Result<Option<Recommendation>> {
		if let Some(recommendation) = self.buffer.pop_front() {
			return Ok(Some(recommendation));
		}

		if self.drained {
			return Ok(None);
		}

		let page = (self.fetch)(self.offset)?;

		self.offset += page.fetched;
		self.drained = page.fetched == 0 || self.offset >= page.total;
		self.buffer.extend(page.recommendation);

		Ok(self.buffer.pop_front())
	}
}
