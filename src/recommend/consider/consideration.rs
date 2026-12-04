use std::{io::Write, ops::ControlFlow, path::Path};

use console::Term;
use listen_clock::Clock;

use crate::{library, r#match};

use super::{
	super::{declined, recommendation::Recommendation},
	reader::Reader,
	settle::{Step, settle},
};

pub(in crate::recommend) async fn consider(
	path: &Path,
	index: usize,
	recommendation: Recommendation,
	clock: &dyn Clock,
	out: &mut (dyn Write + Send),
	err: &mut (dyn Write + Send),
	term: &Term,
) -> miette::Result<ControlFlow<()>> {
	let mbid = recommendation.mbid;
	let id = mbid.to_string();

	settle(
		out,
		err,
		term,
		index,
		recommendation,
		&Reader {
			clock,
			tag_label: &library::tag::label,
		},
		Step {
			declare: &mut || r#match::declare(path, &id),
			decline: &mut || declined::add(mbid),
			run: Box::pin(r#match::run(path, &id, true)),
		},
	)
	.await
}
