use std::collections::HashMap;

use chrono::NaiveDate;
use musicbrainz_rs::MusicBrainzClient;

use crate::declaration::Source;

use super::{
	artist::artist,
	browse::{Browsed, browse},
};

pub(super) struct Catalogue {
	pub artist: String,
	pub recording: Vec<Source>,
	pub released: HashMap<Source, NaiveDate>,
}

pub(super) async fn catalogue(
	client: &MusicBrainzClient,
	mbid: Source,
) -> miette::Result<Catalogue> {
	let id = mbid.to_string();
	let found = artist(client, &id).await?;
	let Browsed {
		recording,
		released,
	} = browse(client, &id, &found.name).await?;

	Ok(Catalogue {
		artist: found.name,
		recording,
		released,
	})
}
