use ureq::Agent;

use crate::{args::RecommendSort, declaration::Source, endpoint::Remote, music_brainz::client};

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

pub(in crate::recommend) async fn feed(
	mbid: Source,
	sort: RecommendSort,
	remote: &Remote<'_>,
	catalogue_agent: &Agent,
) -> miette::Result<Fed> {
	let catalogue = catalogue(
		&client(remote.endpoint, catalogue_agent, remote.limiter),
		mbid,
	)
	.await?;

	let mut found = Vec::new();
	for batch in catalogue.recording.chunks(fetch::BATCH) {
		found.extend(popularity(&fetch::popularity(remote, batch)?)?);
	}

	let ranked = rank(sort, &catalogue, found);
	let report = Report {
		artist: catalogue.artist.clone(),
		dated: catalogue.released.len(),
		ranked: ranked.len(),
		recording: catalogue.recording.len(),
		sort,
	};

	Ok(Fed {
		feed: Box::new(Queue::new(ranked)),
		report: feed::Report::ListenCount(report),
	})
}
