use std::cell::RefCell;

use crate::decide::Decide;

pub(in crate::dump) struct Asking {
	answer: bool,
	asked: RefCell<Vec<(String, bool)>>,
}

impl Asking {
	pub(in crate::dump) fn answering(answer: bool) -> Self {
		Self {
			answer,
			asked: RefCell::new(Vec::new()),
		}
	}

	pub(in crate::dump) fn asked(&self) -> Vec<(String, bool)> {
		self.asked.borrow().clone()
	}
}

impl Decide for Asking {
	fn confirm(&self, question: &str, default: bool) -> miette::Result<bool> {
		self.asked.borrow_mut().push((question.to_owned(), default));

		Ok(self.answer)
	}
}
