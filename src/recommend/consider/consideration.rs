use std::{io::Write, ops::ControlFlow};

use console::Term;

use crate::{
	library,
	r#match::{self, Desk, Reach},
};

use super::{
	super::{declined, place::Place, recommendation::Recommendation},
	reader::Reader,
	settle::{Step, settle},
	shared_write::SharedWrite,
};

pub(in crate::recommend) async fn consider(
	place: &Place<'_>,
	index: usize,
	recommendation: Recommendation,
	reach: &Reach<'_>,
	out: &mut (dyn Write + Send),
	err: &mut (dyn Write + Send),
	term: &Term,
) -> miette::Result<ControlFlow<()>> {
	let mbid = recommendation.mbid;
	let id = mbid.to_string();
	let shared_out = SharedWrite::new(out);
	let shared_err = SharedWrite::new(err);
	let mut matching = Desk {
		declaration: place.declaration,
		out: &mut &shared_out,
		recommend: true,
		term,
	};

	settle(
		&mut &shared_out,
		&mut &shared_err,
		term,
		index,
		recommendation,
		&Reader {
			clock: reach.clock.as_ref(),
			tag_label: &library::tag::label,
		},
		Step {
			declare: &mut || {
				r#match::declare(
					&mut Desk {
						declaration: place.declaration,
						out: &mut &shared_out,
						recommend: true,
						term,
					},
					&id,
				)
			},
			decline: &mut || declined::add(place.cache, mbid),
			run: Box::pin(r#match::run_on(&mut matching, reach, &id, &mut &shared_err)),
		},
	)
	.await
}
