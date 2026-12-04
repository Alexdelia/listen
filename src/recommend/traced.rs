use std::{io::Write, path::Path};

use super::{
	feed::Report,
	local::Local,
	request::Request,
	skip::Skip,
	stream::Stream,
	trace::{self, Arg, Document},
};

pub(super) struct Tracing<'tracing> {
	pub limit: usize,
	pub recording: &'tracing Path,
}

pub(super) fn traced(
	out: &mut dyn Write,
	request: Request<'_>,
	tracing: &Tracing<'_>,
	local: Option<&Local>,
	report: Vec<Report>,
	stream: &mut Stream,
	skip: &mut Skip,
) -> miette::Result<()> {
	let count = skip.count();
	let mut pick = trace::collect(stream, skip, tracing.limit)?;
	if let Some(opened) = local {
		trace::attach_artist(&opened.index.db, &mut pick)?;
	}
	let recommendation = pick
		.into_iter()
		.map(|each| each.labelled(tracing.recording))
		.collect();

	trace::write(
		&Document {
			arg: Arg {
				island: request.arg,
				limit: tracing.limit,
				sort: request.sort,
				source: request.source,
				target: request.target,
				unlistened: request.unlistened,
			},
			feed: report
				.into_iter()
				.map(|each| each.labelled(tracing.recording))
				.collect(),
			index: local.map(|opened| &opened.index.meta),
			recommendation,
			skip: count,
			skipped: stream.skipped(),
		},
		out,
	)
}
