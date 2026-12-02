use std::path::Path;

use super::{
	assemble::{Built, built},
	consider,
	feed::{self, Feed},
	mode::Mode,
	request::Request,
	selection,
	skip::Skip,
	stream::Stream,
	trace,
};

#[expect(
	clippy::future_not_send,
	reason = "the feeds are `Box<dyn Feed>` trait objects, which are not `Send`"
)]
pub(crate) async fn run(path: &Path, request: Request<'_>) -> miette::Result<()> {
	selection::ensure_arg(request.source, request.arg)?;
	let mode = Mode::of(request.trace);

	let Some(Built { fed, local }) = built(path, request, &mode).await? else {
		return Ok(());
	};

	let (feed, report): (Vec<Box<dyn Feed>>, Vec<feed::Report>) =
		fed.into_iter().map(|fed| (fed.feed, fed.report)).unzip();
	let mut skip = Skip::load(path)?;
	let mut stream = Stream::new(feed, request.unlistened);

	let Mode::Trace { limit } = mode else {
		for report in &report {
			report.print();
		}

		return interact(path, &mut stream, &mut skip).await;
	};

	let count = skip.count();
	let mut recommendation = trace::collect(&mut stream, &mut skip, limit)?;
	if let Some(local) = &local {
		trace::attach_artist(&local.index.db, &mut recommendation)?;
	}

	trace::write(&trace::Document {
		arg: trace::Arg {
			target: request.target,
			source: request.source,
			sort: request.sort,
			unlistened: request.unlistened,
			limit,
			island: request.arg,
		},
		index: local.as_ref().map(|local| &local.index.meta),
		skip: count,
		feed: report,
		recommendation,
		skipped: stream.skipped(),
	})
}

#[expect(
	clippy::future_not_send,
	reason = "the feeds are `Box<dyn Feed>` trait objects, which are not `Send`"
)]
async fn interact(path: &Path, stream: &mut Stream, skip: &mut Skip) -> miette::Result<()> {
	while let Some(shown) = stream.next(skip)? {
		if consider::consider(path, shown.index, &shown.recommendation)
			.await?
			.is_break()
		{
			return Ok(());
		}
	}

	Ok(())
}
