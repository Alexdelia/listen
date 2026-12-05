use std::{io::Write, path::Path};

use console::Term;

pub(crate) struct Desk<'desk> {
	pub declaration: &'desk Path,
	pub out: &'desk mut (dyn Write + Send),
	pub recommend: bool,
	pub term: &'desk Term,
}
