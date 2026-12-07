use crate::{
	endpoint::{Endpoint, Remote},
	music_brainz,
};

use super::Rating;

pub(super) const CHUNK: usize = 200;

const PATH: &str = "/ws/2/rating";

pub(super) fn submit(remote: &Remote<'_>, bearer: &str, rating: &[Rating]) -> miette::Result<()> {
	music_brainz::submit(
		remote,
		bearer,
		&url(remote.endpoint),
		&recording_list(rating),
		"rating",
	)
}

pub(super) fn url(endpoint: &Endpoint) -> String {
	format!("{web}{PATH}", web = endpoint.musicbrainz_web)
}

fn recording_list(rating: &[Rating]) -> String {
	rating
		.iter()
		.map(|&(source, value)| {
			format!("<recording id=\"{source}\"><user-rating>{value}</user-rating></recording>")
		})
		.collect::<Vec<_>>()
		.concat()
}
