use miette::miette;
use musicbrainz_rs::{
	Fetch as _, MusicBrainzClient,
	entity::{artist::Artist, recording::Recording},
};

pub(super) async fn artist(client: &MusicBrainzClient, id: &str) -> miette::Result<Artist> {
	match Artist::fetch()
		.id(id)
		.execute_with_client_async(client)
		.await
	{
		Ok(found) if confirmed(&found.id, id) => Ok(found),
		Ok(_) => Err(not_an_artist(client, id, format!("no artist under {id}")).await),
		Err(failure) => Err(not_an_artist(
			client,
			id,
			format!("failed to fetch artist {id}\n{failure:#?}"),
		)
		.await),
	}
}

pub(super) fn confirmed(fetched: &str, id: &str) -> bool {
	fetched == id
}

async fn not_an_artist(client: &MusicBrainzClient, id: &str, failure: String) -> miette::Report {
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
