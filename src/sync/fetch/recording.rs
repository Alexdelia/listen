use std::path::{Path, PathBuf};

use async_std::channel::Sender;
use miette::miette;
use musicbrainz_rs::entity::recording::Recording;

use crate::{
	declaration::Source,
	library::recording::path_in,
	streaming_source::{StreamingSource, streaming_url},
};

use super::{
	super::{
		channel::{Action, Status, report},
		download_order,
	},
	Fetching,
};

type Url = (StreamingSource, String);

pub(super) async fn fetched(
	entry: Source,
	recording: &Recording,
	fetching: &Fetching,
	tx: &Sender<Status>,
) -> Option<PathBuf> {
	let path = path_in(&fetching.recording_dir, entry);

	let carried = streaming_url(recording).collect::<Vec<_>>();
	let adopted = fetching.adopt(entry, &path, &carried);
	if matches!(adopted, Ok(true)) {
		report(tx, Action::FetchStreaming, Ok(())).await;

		return Some(path);
	}

	let unadopted = adopted.err().map_or_else(String::default, |shown| {
		format!("\nfailed to adopt the prefetched file\n{shown}")
	});

	let status = streaming(entry, recording).and_then(|url_list| {
		downloaded(fetching, url_list, &path).map_err(|error| {
			error.wrap_err(format!(
				"failed to download {entry} ({title}){unadopted}",
				title = recording.title
			))
		})
	});
	let landed = status.is_ok();

	report(tx, Action::FetchStreaming, status).await;

	landed.then_some(path)
}

fn streaming(entry: Source, recording: &Recording) -> miette::Result<Vec<Url>> {
	let title = &recording.title;
	let Some(relations) = recording.relations.as_ref() else {
		return Err(miette!("no relations for {entry} ({title})"));
	};

	let url_list = streaming_url(recording)
		.filter_map(|url| Some((StreamingSource::try_from(url.as_str()).ok()?, url)))
		.collect::<Vec<_>>();

	if url_list.is_empty() {
		return Err(miette!(
			"no streaming urls for {entry} ({title})\n{relations:#?}"
		));
	}

	Ok(url_list)
}

fn downloaded(fetching: &Fetching, mut url_list: Vec<Url>, path: &Path) -> miette::Result<()> {
	download_order::sort(&mut url_list, |url| {
		(fetching.is_song)(fetching.run.as_ref(), url)
	});

	let mut last = Ok(());
	for (source, url) in url_list {
		last = source.download(fetching.run.as_ref(), (fetching.client_id)(), &url, path);
		if last.is_ok() {
			break;
		}
	}

	last
}
