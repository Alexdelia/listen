mod catalogue;
#[cfg(test)]
mod catalogue_test;
mod fetch;
mod payload;
#[cfg(test)]
mod payload_test;
mod rank;
#[cfg(test)]
mod rank_test;
mod render;
#[cfg(test)]
mod render_test;
mod report;

use crate::{args::RecommendSort, declaration::Source};

use super::{
	feed::{self, Fed},
	queue::Queue,
};

use catalogue::catalogue;
use payload::popularity;
use rank::rank;

pub(super) use report::Report;

pub(super) async fn feed(mbid: Source, sort: RecommendSort) -> miette::Result<Fed> {
	let catalogue = catalogue(mbid).await?;

	let mut found = Vec::new();
	for batch in catalogue.recording.chunks(fetch::BATCH) {
		found.extend(popularity(&fetch::popularity(batch)?)?);
	}

	let ranked = rank(sort, &catalogue, found);
	let report = Report {
		artist: catalogue.artist.clone(),
		sort,
		recording: catalogue.recording.len(),
		dated: catalogue.released.len(),
		ranked: ranked.len(),
	};

	Ok(Fed {
		feed: Box::new(Queue::new(ranked)),
		report: feed::Report::ListenCount(report),
	})
}
