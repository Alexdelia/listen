use async_std::task::block_on;

use crate::{
	r#match::Reach, meta_brainz::Limiter, place::Place, tag_suggestion::Suggester, world::World,
};

use super::{consider::consider, feed::Report, interact::interact, skip::Skip, stream::Stream};

pub(super) fn walk(
	world: &mut World,
	place: &Place<'_>,
	limiter: &Limiter,
	report: Vec<Report>,
	stream: &mut Stream,
	skip: &mut Skip,
	suggesting: bool,
) -> miette::Result<()> {
	report
		.into_iter()
		.try_for_each(|each| each.print(&mut *world.out))?;

	let suggester = Suggester::wired(world, limiter, suggesting);
	let reach = Reach {
		agent: &world.agent,
		clock: &world.clock,
		endpoint: &world.endpoint,
		limiter,
		run: world.run.as_ref(),
		suggest: &suggester,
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
