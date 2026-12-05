use async_std::task::block_on;

use crate::{r#match::Reach, meta_brainz::Limiter, world::World};

use super::{
	consider::consider, feed::Report, interact::interact, place::Place, skip::Skip, stream::Stream,
};

pub(super) fn walk(
	world: &mut World,
	place: &Place<'_>,
	limiter: &Limiter,
	report: Vec<Report>,
	stream: &mut Stream,
	skip: &mut Skip,
) -> miette::Result<()> {
	report
		.into_iter()
		.try_for_each(|each| each.print(&mut *world.out))?;

	let reach = Reach {
		clock: &world.clock,
		endpoint: &world.endpoint,
		limiter,
		run: world.run.as_ref(),
	};

	interact(stream, skip, &mut |shown| {
		block_on(consider(
			place,
			shown.index,
			shown.recommendation,
			&reach,
			&mut *world.out,
			&mut *world.err,
			&world.term,
		))
	})
}
