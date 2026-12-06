use std::path::Path;

use miette::miette;
use musicbrainz_rs::{Fetch as _, MusicBrainzClient, entity::recording::Recording};

use crate::{declaration::Entry, library::recording::path_in};

use super::{
	super::{said::said, tag},
	Walk,
};

pub(in crate::sync) async fn run(
	list: &[Entry],
	client: &MusicBrainzClient,
	walk: &mut Walk<'_>,
) -> miette::Result<()> {
	let existing = list
		.iter()
		.filter(|entry| path_in(walk.recording_dir, entry.source).exists())
		.collect::<Vec<_>>();

	walk.start(existing.len());

	let mut error_list = vec![];

	for entry in existing {
		if let Err(error) = refreshed(entry, client, walk.recording_dir).await {
			error_list.push(error);
		}

		walk.bar.inc(1);
	}

	walk.bar.finish();

	said(&error_list, walk.err)
}

async fn refreshed(
	entry: &Entry,
	client: &MusicBrainzClient,
	recording_dir: &Path,
) -> miette::Result<()> {
	let path = path_in(recording_dir, entry.source);

	let recording = Recording::fetch()
		.id(&entry.source.to_string())
		.with_aliases()
		.with_artists()
		.with_genres()
		.with_tags()
		.execute_with_client_async(client)
		.await
		.map_err(|error| miette!("failed to fetch {}\n{error}", entry.source))?;

	tag::write(&path, &recording)
}
