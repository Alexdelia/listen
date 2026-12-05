use std::io::Write;

use console::Term;

pub(in crate::outlier) struct Desk<'desk> {
	pub err: &'desk mut dyn Write,
	pub out: &'desk mut dyn Write,
	pub term: &'desk Term,
}
