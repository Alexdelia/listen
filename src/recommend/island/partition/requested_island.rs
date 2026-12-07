use std::path::Path;

use super::{super::seed::Library, island::Island, library_genre::read_genre, request::Request};

pub(in crate::recommend::island) fn requested(
	library: &Library,
	request: &Request,
	recording: &Path,
) -> miette::Result<Vec<Island>> {
	let (name, member) =
		super::requested::island(library, &read_genre(library, recording), request)?;

	Ok(vec![Island { member, name }])
}
