use std::{
	cell::RefCell,
	io::{self, Write},
	rc::Rc,
};

#[derive(Clone, Default)]
pub(crate) struct Sink(Rc<RefCell<Vec<u8>>>);

impl Sink {
	pub(crate) fn text(&self) -> String {
		String::from_utf8(self.0.borrow().clone()).unwrap()
	}
}

impl Write for Sink {
	fn flush(&mut self) -> io::Result<()> {
		Ok(())
	}

	fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
		self.0.borrow_mut().extend_from_slice(buf);

		Ok(buf.len())
	}
}
