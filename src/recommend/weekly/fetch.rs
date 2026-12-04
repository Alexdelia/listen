use crate::{
	declaration::Source,
	endpoint::{Endpoint, Remote},
	listen_brainz,
	meta_brainz::limiter,
};

const COUNT: usize = 1000;

pub(super) fn created_for(username: &str) -> miette::Result<String> {
	body(
		&format!("user/{username}/playlists/createdfor?count={COUNT}"),
		&format!("failed to fetch the playlists created for {username}"),
	)
}

pub(super) fn playlist(mbid: Source) -> miette::Result<String> {
	body(
		&format!("playlist/{mbid}"),
		&format!("failed to fetch playlist {mbid}"),
	)
}

fn body(path: &str, failure: &str) -> miette::Result<String> {
	Ok(listen_brainz::get(
		&Remote {
			agent: listen_agent::status_kept(),
			clock: &listen_clock::Wall,
			endpoint: &Endpoint::real(),
			limiter: &limiter(),
		},
		path,
		failure,
	)?
	.body)
}
