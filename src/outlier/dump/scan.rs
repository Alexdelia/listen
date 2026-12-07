use std::io::Write;

use listen_index::own::{self, Own};

use super::{
	super::{
		cache,
		fetch::{Listen, ListenCount},
	},
	Held,
	access::Access,
	held::Carried,
	say,
};

pub(super) fn scanned(
	access: &Access<'_>,
	out: &mut dyn Write,
	err: &mut dyn Write,
	username: &str,
	carried: Option<Carried>,
) -> miette::Result<Option<Held>> {
	say::reading(out)?;

	let Some(played) = own::played(&access.source(), err, username)? else {
		return Ok(None);
	};

	let held = held_of(played, carried);
	cache::dump::write(access.cache, username, &held)?;

	Ok(Some(held))
}

fn held_of(played: Own, carried: Option<Carried>) -> Held {
	let kept = carried.unwrap_or_else(|| Carried::of(&played.dump));

	Held {
		count: counted(played.play),
		covered: kept.covered.max(played.covered),
		dump: played.dump,
		fold: Some(kept.fold),
		gap: kept.gap,
		reached: kept.reached,
		through: kept.through,
	}
}

fn counted(play_list: Vec<own::Play>) -> ListenCount {
	play_list
		.into_iter()
		.map(|play| {
			(
				play.mbid,
				Listen {
					artist: play.artist,
					count: play.plays,
					track: play.track,
				},
			)
		})
		.collect()
}
