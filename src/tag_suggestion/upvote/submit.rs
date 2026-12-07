use crate::{
	declaration::Source,
	endpoint::{Endpoint, Remote},
	music_brainz,
};

const PATH: &str = "/ws/2/tag";

pub(super) fn submit(
	remote: &Remote<'_>,
	bearer: &str,
	source: Source,
	genres: &[&str],
) -> miette::Result<()> {
	music_brainz::submit(
		remote,
		bearer,
		&url(remote.endpoint),
		&recording_list(source, genres),
		"tag",
	)
}

pub(super) fn url(endpoint: &Endpoint) -> String {
	format!("{web}{PATH}", web = endpoint.musicbrainz_web)
}

pub(super) fn recording_list(source: Source, genres: &[&str]) -> String {
	let tags = genres
		.iter()
		.map(|genre| {
			format!(
				"<user-tag vote=\"upvote\"><name>{}</name></user-tag>",
				escaped(genre)
			)
		})
		.collect::<Vec<_>>()
		.concat();

	format!("<recording id=\"{source}\"><user-tag-list>{tags}</user-tag-list></recording>")
}

pub(super) fn escaped(text: &str) -> String {
	text.chars().fold(String::new(), |mut escaping, character| {
		match character {
			'&' => escaping.push_str("&amp;"),
			'<' => escaping.push_str("&lt;"),
			'>' => escaping.push_str("&gt;"),
			'"' => escaping.push_str("&quot;"),
			'\'' => escaping.push_str("&apos;"),
			other => escaping.push(other),
		}
		escaping
	})
}
