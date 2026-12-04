use listen_index::{keep, own};

use super::{
	super::{cache, fetch::Listen},
	Held,
	held::Carried,
	say,
};

pub(super) fn scanned(username: &str, carried: Option<Carried>) -> miette::Result<Option<Held>> {
	say::reading();

	let Some(own) = own::played(
		&listen_index::Source {
			cache: &listen_cache::root()?,
			clock: &listen_clock::Wall,
			keep: keep::requested(),
			over: listen_index::OVER,
			run: &listen_process::System,
		},
		&mut listen_terminal::Complaint,
		username,
	)?
	else {
		return Ok(None);
	};

	let carried = carried.unwrap_or_else(|| Carried::of(&own.dump));

	let held = Held {
		dump: own.dump,
		reached: carried.reached,
		through: carried.through,
		gap: carried.gap,
		covered: carried.covered.max(own.covered),
		count: own
			.play
			.into_iter()
			.map(|play| {
				(
					play.mbid,
					Listen {
						count: play.plays,
						track: play.track,
						artist: play.artist,
					},
				)
			})
			.collect(),
		fold: Some(carried.fold),
	};

	cache::dump::write(&listen_cache::root()?, username, &held)?;

	Ok(Some(held))
}
