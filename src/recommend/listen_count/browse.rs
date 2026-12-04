use std::collections::HashMap;

use chrono::NaiveDate;
use miette::miette;
use musicbrainz_rs::{Browse as _, MusicBrainzClient, entity::recording::Recording};

use crate::declaration::Source;

use super::release_date::release_date;

const PAGE: u8 = 100;

pub(super) struct Browsed {
	pub recording: Vec<Source>,
	pub released: HashMap<Source, NaiveDate>,
}

pub(super) async fn browse(
	client: &MusicBrainzClient,
	id: &str,
	artist: &str,
) -> miette::Result<Browsed> {
	let mut browsed = Browsed {
		recording: Vec::new(),
		released: HashMap::new(),
	};
	let mut offset = 0;

	loop {
		let page = Recording::browse()
			.by_artist(id)
			.limit(PAGE)
			.offset(offset)
			.execute_with_client_async(client)
			.await
			.map_err(|failure| {
				miette!("failed to browse the recordings of {artist}\n{failure:#?}")
			})?;

		for (mbid, released) in page.entities.iter().filter_map(read) {
			browsed.recording.push(mbid);
			browsed.released.extend(released.map(|date| (mbid, date)));
		}

		offset = offset.saturating_add(u16::from(PAGE));
		if page.entities.is_empty() || i32::from(offset) >= page.count {
			return Ok(browsed);
		}
	}
}

fn read(entity: &Recording) -> Option<(Source, Option<NaiveDate>)> {
	Some((
		entity.id.parse().ok()?,
		entity
			.first_release_date
			.as_ref()
			.and_then(|date| release_date(&date.0)),
	))
}
