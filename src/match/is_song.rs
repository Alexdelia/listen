use super::{link, verify};

pub(crate) fn is_song(url: &str) -> miette::Result<bool> {
	let Some(id) = link::video_id(url) else {
		return Ok(false);
	};

	Ok(verify::verify(&id)?.is_some_and(|info| info.is_song()))
}
