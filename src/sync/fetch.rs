use std::path::{Path, PathBuf};

use async_std::{channel::Sender, task};
use miette::miette;
use musicbrainz_rs::{Fetch, entity::recording::Recording};

use crate::{
	declaration::Source,
	endpoint::Endpoint,
	env::{self, Var},
	library, r#match,
	meta_brainz::limiter,
	music_brainz,
	prefetch::Prefetch,
	streaming_source::{self, StreamingSource},
};

use super::{
	channel::{Action, Status, report},
	download_order, gain, tag,
};

pub(super) async fn fetch(sync: &[Source], gain_ready: bool, tx: Sender<Status>) {
	let client = music_brainz::client(&Endpoint::real(), listen_agent::shared(), &limiter());

	let mut handles = vec![];

	for entry in sync {
		let res = Recording::fetch()
			.id(&entry.to_string())
			.with_aliases()
			.with_artists()
			.with_genres()
			.with_tags()
			.with_url_relations()
			.execute_with_client_async(&client)
			.await;

		let Ok(recording) = res else {
			report(
				&tx,
				Action::FetchMusicBrainz,
				Err(miette!("failed to fetch {entry}\n{res:#?}")),
			)
			.await;

			continue;
		};

		report(&tx, Action::FetchMusicBrainz, Ok(())).await;

		let entry = *entry;

		let tcx = tx.clone();
		handles.push(task::spawn(async move {
			let Some(path) = fetch_recording(&entry, &recording, &tcx).await else {
				return;
			};

			add_metadata(&path, recording, &tcx).await;
			if gain_ready {
				add_gain(&path, &tcx).await;
			}
		}));
	}

	for handle in handles {
		handle.await;
	}
}

async fn fetch_recording(
	entry: &Source,
	recording: &Recording,
	tx: &Sender<Status>,
) -> Option<PathBuf> {
	let title = &recording.title;
	let path = library::recording::path(*entry);

	let carried = streaming_source::streaming_url(recording).collect::<Vec<_>>();
	let adopted = Prefetch::cached().and_then(|prefetch| prefetch.adopt(*entry, &path, &carried));
	if matches!(adopted, Ok(true)) {
		report(tx, Action::FetchStreaming, Ok(())).await;

		return Some(path);
	}

	let Some(relations) = &recording.relations else {
		report(
			tx,
			Action::FetchStreaming,
			Err(miette!("no relations for {entry} ({title})")),
		)
		.await;

		return None;
	};

	let mut urls = streaming_source::streaming_url(recording)
		.filter_map(|url| Some((StreamingSource::try_from(url.as_str()).ok()?, url)))
		.collect::<Vec<_>>();

	if urls.is_empty() {
		report(
			tx,
			Action::FetchStreaming,
			Err(miette!(
				"no streaming urls for {entry} ({title})\n{relations:#?}"
			)),
		)
		.await;

		return None;
	}

	let unadopted = adopted.err().map_or_else(String::default, |e| {
		format!("\nfailed to adopt the prefetched file\n{e:?}")
	});
	let mut err: Option<miette::Report> = None;

	download_order::sort(&mut urls, |url| r#match::is_song(url).unwrap_or(false));

	for url in urls {
		match url.0.download(
			&listen_process::System,
			env::get(Var::SoundcloudClientId),
			&url.1,
			&path,
		) {
			Ok(()) => {
				report(tx, Action::FetchStreaming, Ok(())).await;

				return Some(path);
			}
			Err(e) => {
				err = Some(e);
			}
		}
	}

	if let Some(e) = err {
		report(
			tx,
			Action::FetchStreaming,
			Err(e.wrap_err(format!("failed to download {entry} ({title}){unadopted}"))),
		)
		.await;
	}

	None
}

async fn add_metadata(path: &Path, recording: Recording, tx: &Sender<Status>) {
	let status = tag::write(path, &recording);

	report(tx, Action::AddMetadata, status).await;
}

async fn add_gain(path: &Path, tx: &Sender<Status>) {
	report(tx, Action::AddGain, gain::write(path)).await;
}
