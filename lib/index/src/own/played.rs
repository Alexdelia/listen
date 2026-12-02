use crate::index;

use super::{
	listened_as::listened_as,
	scan::{self, Play},
	unpacked::dumped,
};

pub struct Own {
	pub dump: String,
	pub covered: i64,
	pub play: Vec<Play>,
}

pub fn played(username: &str) -> miette::Result<Option<Own>> {
	let dir = index::dir()?;

	let Some(own) = listened_as(&dir, username)? else {
		return Ok(None);
	};
	let Some(listen) = dumped()? else {
		return Ok(None);
	};

	let scanned = scan::of(&index::session::of(&dir)?, &listen.dir, own)?;

	if scanned.play.is_empty() {
		return Ok(None);
	}

	Ok(Some(Own {
		dump: listen.name,
		covered: scanned.covered,
		play: scanned.play,
	}))
}
