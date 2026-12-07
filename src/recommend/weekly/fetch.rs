use crate::{declaration::Source, endpoint::Remote, listen_brainz};

const COUNT: usize = 1000;

pub(super) fn created_for(remote: &Remote<'_>, username: &str) -> miette::Result<String> {
	body(
		remote,
		&format!("user/{username}/playlists/createdfor?count={COUNT}"),
		&format!("failed to fetch the playlists created for {username}"),
	)
}

pub(super) fn playlist(remote: &Remote<'_>, mbid: Source) -> miette::Result<String> {
	body(
		remote,
		&format!("playlist/{mbid}"),
		&format!("failed to fetch playlist {mbid}"),
	)
}

fn body(remote: &Remote<'_>, path: &str, failure: &str) -> miette::Result<String> {
	Ok(listen_brainz::get(remote, path, failure)?.body)
}
