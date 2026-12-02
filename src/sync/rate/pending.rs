use crate::{
	declaration::{
		Entry, Source,
		value::{self, Value},
	},
	env::{self, Var},
	music_brainz::auth,
};

use super::cache;

pub(super) type Rating = (Source, Value);

pub(in crate::sync) struct Pending {
	client: auth::Client,
	pub submitted: cache::Submitted,
	pub rating: Vec<Rating>,
}

pub(in crate::sync) fn pending(list: &[Entry]) -> miette::Result<Option<Pending>> {
	if !env::enabled_unless_off(Var::MusicBrainzRating) {
		return Ok(None);
	}

	let Some(client) = auth::client() else {
		return Ok(None);
	};

	let submitted = cache::read()?;

	let rating = list
		.iter()
		.map(|entry| (entry.s, value::from_q(entry.q)))
		.filter(|(source, value)| submitted.get(source) != Some(value))
		.collect();

	Ok(Some(Pending {
		client,
		submitted,
		rating,
	}))
}

pub(in crate::sync) fn acquire(pending: &Pending) -> miette::Result<Option<String>> {
	auth::acquire(&pending.client)
}
