use std::fmt::Write;

use crate::{
	declaration::Source,
	endpoint::{Endpoint, Remote},
	meta_brainz::limiter,
	music_brainz,
};

const ENDPOINT: &str = "https://musicbrainz.org/ws/2/tag";

pub(super) fn submit(bearer: &str, source: Source, genres: &[&str]) -> miette::Result<()> {
	music_brainz::submit(
		&Remote {
			agent: listen_agent::status_kept(),
			clock: &listen_clock::Wall,
			endpoint: &Endpoint::real(),
			limiter: &limiter(),
		},
		bearer,
		ENDPOINT,
		&recording_list(source, genres),
		"tag",
	)
}

pub(super) fn recording_list(source: Source, genres: &[&str]) -> String {
	let mut tags = String::new();
	for genre in genres {
		let _ = write!(
			tags,
			"<user-tag vote=\"upvote\"><name>{}</name></user-tag>",
			escaped(genre)
		);
	}

	format!("<recording id=\"{source}\"><user-tag-list>{tags}</user-tag-list></recording>")
}

pub(super) fn escaped(text: &str) -> String {
	text.chars().fold(String::new(), |mut out, c| {
		match c {
			'&' => out.push_str("&amp;"),
			'<' => out.push_str("&lt;"),
			'>' => out.push_str("&gt;"),
			'"' => out.push_str("&quot;"),
			'\'' => out.push_str("&apos;"),
			c => out.push(c),
		}
		out
	})
}
