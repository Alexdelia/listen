use std::io::Write;

use console::Term;
use listen_process::Run;

pub(in crate::sync) struct Login<'login> {
	pub err: &'login mut dyn Write,
	pub out: &'login mut dyn Write,
	pub run: &'login dyn Run,
	pub term: &'login Term,
}
