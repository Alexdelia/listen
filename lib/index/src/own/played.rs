use std::io::Write;

use crate::index;

use super::{
	listened_as::listened_as,
	scan::{self, Play},
	source::Source,
	unpacked::dumped,
};

#[derive(Debug)]
pub struct Own {
	pub covered: i64,
	pub dump: String,
	pub play: Vec<Play>,
}

pub fn played(
	source: &Source<'_>,
	err: &mut dyn Write,
	username: &str,
) -> miette::Result<Option<Own>> {
	let Some(own) = listened_as(source, err, username)? else {
		return Ok(None);
	};
	let Some(listen) = dumped(err, source.cache)? else {
		return Ok(None);
	};

	let scanned = scan::of(
		&index::session::of(&index::dir(source.cache))?,
		&listen.dir,
		own,
	)?;

	if scanned.play.is_empty() {
		return Ok(None);
	}

	Ok(Some(Own {
		covered: scanned.covered,
		dump: listen.name,
		play: scanned.play,
	}))
}
