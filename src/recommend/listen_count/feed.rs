use crate::{args::RecommendSort, declaration::Source};

use super::{
	super::{
		feed::{self, Fed},
		queue::Queue,
	},
	catalogue::catalogue,
	fetch,
	payload::popularity,
	rank::rank,
	report::Report,
};

pub(in crate::recommend) async fn feed(mbid: Source, sort: RecommendSort) -> miette::Result<Fed> {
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
