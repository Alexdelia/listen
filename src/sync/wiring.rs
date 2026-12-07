use std::io::Write;

use listen_process::Run;

use crate::{env::Var, music_brainz::auth};

pub(super) struct Wiring {
	pub credential: fn(&mut dyn Write) -> miette::Result<Option<auth::Client>>,
	pub env: fn(Var) -> miette::Result<String>,
	pub is_song: fn(&dyn Run, &str) -> bool,
	pub rating: bool,
}
