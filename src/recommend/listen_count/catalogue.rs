use std::collections::HashMap;

use chrono::NaiveDate;
use miette::miette;
use musicbrainz_rs::{
	Browse, Fetch,
	entity::{artist::Artist, recording::Recording},
};

use crate::{declaration::Source, endpoint::Endpoint, meta_brainz::limiter, music_brainz};

const PAGE: u8 = 100;
const FIRST_MONTH: u32 = 1;
const FIRST_DAY: u32 = 1;

pub(super) struct Catalogue {
	pub artist: String,
	pub recording: Vec<Source>,
	pub released: HashMap<Source, NaiveDate>,
}

pub(super) async fn catalogue(mbid: Source) -> miette::Result<Catalogue> {
	let client = music_brainz::client(&Endpoint::real(), listen_agent::shared(), &limiter());
	let id = mbid.to_string();

	let artist = match Artist::fetch()
		.id(&id)
		.execute_with_client_async(&client)
		.await
	{
		Ok(artist) if confirmed(&artist.id, &id) => artist,
		Ok(_) => {
			return Err(not_an_artist(&client, &id, format!("no artist under {id}")).await);
		}
		Err(e) => {
			return Err(not_an_artist(
				&client,
				&id,
				format!("failed to fetch artist {id}\n{e:#?}"),
			)
			.await);
		}
	};

	let mut recording = Vec::new();
	let mut released = HashMap::new();
	let mut offset = 0;
	loop {
		let page = Recording::browse()
			.by_artist(&id)
			.limit(PAGE)
			.offset(offset)
			.execute_with_client_async(&client)
			.await
			.map_err(|e| {
				miette!(
					"failed to browse the recordings of {name}\n{e:#?}",
					name = artist.name
				)
			})?;

		for entity in &page.entities {
			let Ok(mbid) = entity.id.parse::<Source>() else {
				continue;
			};

			recording.push(mbid);

			if let Some(date) = entity
				.first_release_date
				.as_ref()
				.and_then(|date| release_date(&date.0))
			{
				released.insert(mbid, date);
			}
		}

		offset = offset.saturating_add(u16::from(PAGE));
		if page.entities.is_empty() || i32::from(offset) >= page.count {
			break;
		}
	}

	Ok(Catalogue {
		artist: artist.name,
		recording,
		released,
	})
}

pub(super) fn release_date(date: &str) -> Option<NaiveDate> {
	let mut part = date.split('-');

	let year = part.next()?.parse().ok()?;
	let month = part.next().and_then(number).unwrap_or(FIRST_MONTH);
	let day = part.next().and_then(number).unwrap_or(FIRST_DAY);

	NaiveDate::from_ymd_opt(year, month, day)
}

fn number(part: &str) -> Option<u32> {
	part.parse().ok()
}

pub(super) fn confirmed(fetched: &str, id: &str) -> bool {
	fetched == id
}

async fn not_an_artist(
	client: &musicbrainz_rs::MusicBrainzClient,
	id: &str,
	failure: String,
) -> miette::Report {
	if Recording::fetch()
		.id(id)
		.execute_with_client_async(client)
		.await
		.is_ok_and(|recording| confirmed(&recording.id, id))
	{
		return miette!(
			help = "listenbrainz only recommends by listen count for an artist mbid",
			"{id} is a recording, not an artist"
		);
	}

	miette!("{failure}")
}
