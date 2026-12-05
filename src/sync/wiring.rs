use std::io::Write;

use crate::{env::Var, music_brainz::auth};

pub(super) struct Wiring {
	pub credential: fn(&mut dyn Write) -> miette::Result<Option<auth::Client>>,
	pub env: fn(Var) -> miette::Result<String>,
	pub is_song: fn(&str) -> bool,
	pub rating: bool,
}
