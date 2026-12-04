use async_std::task::block_on;

use crate::world::World;

use super::{
	consider::consider, feed::Report, interact::interact, place::Place, skip::Skip, stream::Stream,
};

pub(super) fn walk(
	world: &mut World,
	place: &Place<'_>,
	report: Vec<Report>,
	stream: &mut Stream,
	skip: &mut Skip,
) -> miette::Result<()> {
	report
		.into_iter()
		.try_for_each(|each| each.print(&mut *world.out))?;

	interact(stream, skip, &mut |shown| {
		block_on(consider(
			place,
			shown.index,
			shown.recommendation,
			world.clock.as_ref(),
			&mut *world.out,
			&mut *world.err,
			&world.term,
		))
	})
}
