use std::io::Write;

use async_std::channel::{self, Sender};
use listen_clock::Clock;
use miette::IntoDiagnostic as _;

use crate::{
	declaration::parse, draw_target::draw_target, meta_brainz::Limiter, prefetch::Prefetch, prompt,
	world::World,
};

use super::{
	channel::Status,
	fetch_crew::fetch_crew,
	filter::{self, GroupedEntry, SyncEntry},
	place::Place,
	process::process,
	progress::{self, Count},
	rate,
	rating::{Rating, acquire_rating},
	rating_pending::rating_pending,
	report,
	ungained::ungained,
	wiring::Wiring,
};

pub(super) fn session(
	world: &mut World,
	place: &Place<'_>,
	wiring: &Wiring,
	limiter: &Limiter,
) -> miette::Result<()> {
	let list = parse::parse(place.declaration)?;
	pruned(place, world.clock.as_ref(), &mut *world.err)?;
	let pending = rating_pending(world, place, wiring, limiter, &list)?;
	let filter::Filtered { entry: sync, kept } = filter::sync(&place.library, list)?;

	if !proceeding(world, &sync)? {
		return Ok(());
	}

	let ungained = ungained(
		world.run.as_ref(),
		&mut *world.err,
		place.library.recording,
		kept,
	)?;
	let (tx, rx) = channel::unbounded();
	let rating = rated(world, pending, &tx);
	let total = Count::of(&sync, ungained.as_deref(), rating.count);

	process(
		fetch_crew(world, place, wiring, limiter, ungained.is_some()),
		sync,
		ungained,
		rating.submission,
		tx,
	);
	writeln!(world.out).into_diagnostic()?;
	progress::render(total, &rx, draw_target(&world.bar), &mut *world.err)
}

fn pruned(place: &Place<'_>, clock: &dyn Clock, err: &mut dyn Write) -> miette::Result<()> {
	let Err(error) = (place.cache)().and_then(|root| Prefetch::in_cache(&root).prune(clock)) else {
		return Ok(());
	};

	let shown = format!("{error:?}");
	writeln!(err, "{shown}").into_diagnostic()
}

fn proceeding(world: &mut World, sync: &GroupedEntry<SyncEntry>) -> miette::Result<bool> {
	if !report::report(&mut *world.out, sync)? {
		return Ok(true);
	}

	prompt::confirm(&world.term, "proceed with update", true)
}

fn rated(world: &mut World, pending: Option<rate::Pending>, tx: &Sender<Status>) -> Rating {
	acquire_rating(
		pending,
		&mut rate::Login {
			err: &mut *world.err,
			out: &mut *world.out,
			run: world.run.as_ref(),
			term: &world.term,
		},
		tx,
	)
}
