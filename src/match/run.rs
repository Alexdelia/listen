use std::{io::Write, path::Path};

use miette::miette;
use musicbrainz_rs::{Fetch as _, MusicBrainzClient, entity::recording::Recording};

use crate::{meta_brainz::limiter, music_brainz, world::World};

use super::{
	desk::Desk, lookup::Lookup, measured::Measured, outcome::Outcome, output, reach::Reach,
	route::route, suggest::Suggest,
};

pub(crate) async fn run(
	world: &mut World,
	path: &Path,
	mbid: &str,
	suggest: &dyn Suggest,
) -> miette::Result<bool> {
	let mut desk = Desk {
		declaration: path,
		out: &mut *world.out,
		recommend: false,
		term: &world.term,
	};
	let reach = Reach {
		agent: &world.agent,
		clock: &world.clock,
		endpoint: &world.endpoint,
		limiter: &limiter(),
		run: world.run.as_ref(),
		suggest,
	};

	run_on(&mut desk, &reach, mbid, &mut *world.err).await
}

pub(crate) async fn run_on(
	desk: &mut Desk<'_>,
	reach: &Reach<'_>,
	mbid: &str,
	err: &mut (dyn Write + Send),
) -> miette::Result<bool> {
	let client = music_brainz::client(reach.endpoint, reach.agent, reach.limiter);
	let lookup = Lookup {
		agent: reach.agent,
		client: &client,
		endpoint: reach.endpoint,
		run: reach.run,
		suggest: reach.suggest,
	};

	let recording = fetched(&client, mbid).await?;
	let measured = Measured::of(&recording, mbid)?;
	output::recording(desk.out, &recording, &measured.title, measured.length)?;

	let Outcome::Declared { pending, url } = route(&lookup, desk, &measured).await? else {
		return Ok(false);
	};

	pending
		.unwrap_or_else(|| reach.suggest.start(&recording, url.as_deref()))
		.attach(desk.out, err)?;

	Ok(true)
}

async fn fetched(client: &MusicBrainzClient, mbid: &str) -> miette::Result<Recording> {
	Recording::fetch()
		.id(mbid)
		.with_artists()
		.with_aliases()
		.with_genres()
		.with_tags()
		.with_url_relations()
		.execute_with_client_async(client)
		.await
		.map_err(|error| miette!("failed to fetch recording {mbid}\n{error:#?}"))
}
