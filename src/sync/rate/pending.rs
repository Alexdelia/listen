use std::{io::Write, path::PathBuf};

use crate::{
	declaration::{
		Entry, Source,
		value::{self, Value},
	},
	music_brainz::auth,
};

use super::{Wire, cache};

pub(super) type Rating = (Source, Value);

pub(in crate::sync) struct Pending {
	pub cache_root: PathBuf,
	pub client: auth::Client,
	pub rating: Vec<Rating>,
	pub submitted: cache::Submitted,
	pub wire: Wire,
}

pub(in crate::sync) fn pending(
	list: &[Entry],
	client: Option<auth::Client>,
	cache_root: miette::Result<PathBuf>,
	wire: Wire,
	err: &mut dyn Write,
) -> miette::Result<Option<Pending>> {
	let Some(found) = client else {
		return Ok(None);
	};

	let root = cache_root?;
	let submitted = cache::read(&root, err)?;

	let rating = list
		.iter()
		.map(|entry| (entry.source, value::from_q(entry.quality)))
		.filter(|&(source, value)| submitted.get(&source) != Some(&value))
		.collect();

	Ok(Some(Pending {
		cache_root: root,
		client: found,
		rating,
		submitted,
		wire,
	}))
}
