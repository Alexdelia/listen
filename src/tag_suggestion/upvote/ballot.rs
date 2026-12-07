use std::{io::Write, path::Path};

use console::Term;
use listen_process::Run;

use crate::{endpoint::Remote, music_brainz::auth::Client};

pub(in crate::tag_suggestion) type Credential =
	fn(&mut dyn Write) -> miette::Result<Option<Client>>;

pub(in crate::tag_suggestion) struct Ballot<'ballot> {
	pub cache_root: &'ballot Path,
	pub credential: Credential,
	pub err: &'ballot mut dyn Write,
	pub out: &'ballot mut dyn Write,
	pub remote: Remote<'ballot>,
	pub run: &'ballot dyn Run,
	pub term: &'ballot Term,
}
