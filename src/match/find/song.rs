use miette::miette;
use musicbrainz_rs::{MusicBrainzClient, entity::recording::Recording};

use crate::{r#match::verify, streaming_source::StreamingSource};

use super::{
	form,
	found::Found,
	matching,
	miss::{self, Miss},
	query, search,
};

pub(in crate::r#match) async fn song(
	client: &MusicBrainzClient,
	recording: &Recording,
	title: &str,
	length: i64,
	mbid: &str,
) -> miette::Result<Found> {
	let title_form = form::title(recording, title);
	let artist = form::artist(client, recording).await;
	let accepted = form::accepted_title(&title_form);

	let mut miss = Vec::new();

	for id in search::search(&query::build(&title_form, &artist))? {
		let Some(info) = verify::verify(&id)? else {
			continue;
		};

		match matching::check(&accepted, length, &info) {
			None => {
				return Ok(Found {
					url: verify::watch(&id),
					info,
				});
			}
			Some(reason) => miss.push(Miss {
				url: verify::watch(&id),
				reason,
			}),
		}
	}

	Err(miette!(
		"no exact {host} match for {title}\nhttps://musicbrainz.org/recording/{mbid}{block}",
		host = StreamingSource::YouTubeMusic.host(),
		block = miss::block(miss)
	))?
}
