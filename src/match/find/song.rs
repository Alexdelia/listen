use miette::miette;
use musicbrainz_rs::entity::recording::Recording;

use crate::{
	r#match::{lookup::Lookup, verify},
	streaming_source::StreamingSource,
};

use super::{
	form,
	found::Found,
	matching,
	miss::{self, Miss},
	query, search,
};

pub(in crate::r#match) async fn song(
	lookup: &Lookup<'_>,
	recording: &Recording,
	title: &str,
	length: i64,
	mbid: &str,
) -> miette::Result<Found> {
	let title_form = form::title(recording, title);
	let artist = form::artist(lookup.client, recording).await;
	let accepted = form::accepted_title(&title_form);

	let mut miss = Vec::new();

	for id in search::search(lookup.run, &query::build(&title_form, &artist))? {
		let Some(info) = verify::verify(lookup.run, &id)? else {
			continue;
		};

		let url = verify::watch(&id);
		match matching::check(&accepted, length, &info) {
			None => return Ok(Found { info, url }),
			Some(reason) => miss.push(Miss { reason, url }),
		}
	}

	Err(miette!(
		"no exact {host} match for {title}\n{web}/recording/{mbid}{block}",
		host = StreamingSource::YouTubeMusic.host(),
		web = lookup.endpoint.musicbrainz_web,
		block = miss::block(miss)
	))
}
