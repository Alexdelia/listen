use std::io::Write;

use console::Term;
use listen_process::{Halt, Run};
use ureq::Agent;

use crate::{endpoint::Endpoint, tag_suggestion::screen::Screen};

pub(in crate::tag_suggestion) struct Kit<'kit> {
	pub agent: &'kit Agent,
	pub endpoint: &'kit Endpoint,
	pub halt: &'kit Halt,
	pub out: &'kit mut dyn Write,
	pub run: &'kit dyn Run,
	pub screen: &'kit Screen,
	pub term: &'kit Term,
}
