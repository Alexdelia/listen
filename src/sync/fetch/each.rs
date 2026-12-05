use std::sync::Arc;

use async_std::{channel::Sender, task};
use miette::miette;
use musicbrainz_rs::{Fetch as _, MusicBrainzClient, entity::recording::Recording};

use crate::declaration::Source;

use super::{
	super::{
		channel::{Action, Status, report},
		gain, tag,
	},
	Fetching, recording,
};

pub(in crate::sync) async fn fetch(
	sync: &[Source],
	client: &MusicBrainzClient,
	fetching: Arc<Fetching>,
	tx: Sender<Status>,
) {
	let mut handle_list = vec![];

	for &entry in sync {
		let Some(recording) = musicbrainz(entry, client, &tx).await else {
			continue;
		};

		handle_list.push(task::spawn(obtained(
			entry,
			recording,
			Arc::clone(&fetching),
			tx.clone(),
		)));
	}

	for handle in handle_list {
		handle.await;
	}
}

async fn musicbrainz(
	entry: Source,
	client: &MusicBrainzClient,
	tx: &Sender<Status>,
) -> Option<Recording> {
	let res = Recording::fetch()
		.id(&entry.to_string())
		.with_aliases()
		.with_artists()
		.with_genres()
		.with_tags()
		.with_url_relations()
		.execute_with_client_async(client)
		.await;

	let Ok(recording) = res else {
		report(
			tx,
			Action::FetchMusicBrainz,
			Err(miette!("failed to fetch {entry}\n{res:#?}")),
		)
		.await;

		return None;
	};

	report(tx, Action::FetchMusicBrainz, Ok(())).await;

	Some(recording)
}

async fn obtained(
	entry: Source,
	recording: Recording,
	fetching: Arc<Fetching>,
	tx: Sender<Status>,
) {
	let Some(path) = recording::fetched(entry, &recording, &fetching, &tx).await else {
		return;
	};

	report(&tx, Action::AddMetadata, tag::write(&path, &recording)).await;
	if fetching.gain_ready {
		report(
			&tx,
			Action::AddGain,
			gain::write(fetching.run.as_ref(), &path),
		)
		.await;
	}
}
