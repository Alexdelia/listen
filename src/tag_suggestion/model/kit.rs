use std::io::Write;

use console::Term;
use listen_process::Run;
use ureq::Agent;

use crate::endpoint::Endpoint;

pub(in crate::tag_suggestion) struct Kit<'kit> {
	pub agent: &'kit Agent,
	pub bar: &'kit Term,
	pub endpoint: &'kit Endpoint,
	pub out: &'kit mut dyn Write,
	pub run: &'kit dyn Run,
	pub term: &'kit Term,
}
