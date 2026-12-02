use super::{super::seed::Library, island::Island, library_genre::read_genre, request::Request};

pub(in crate::recommend::island) fn requested(
	library: &Library,
	request: &Request,
) -> miette::Result<Vec<Island>> {
	let (name, member) = super::requested::island(library, &read_genre(library), request)?;

	Ok(vec![Island { name, member }])
}
