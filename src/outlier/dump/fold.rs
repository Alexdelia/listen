use std::io::Write;

use listen_index::own;

use super::{
	super::{
		cache,
		fetch::{Listen, ListenCount},
	},
	Held,
	access::Access,
};

pub(super) fn folded(
	access: &Access<'_>,
	err: &mut (dyn Write + Send),
	username: &str,
	held: &mut Held,
) -> miette::Result<()> {
	let reached = held.reach().to_owned();

	own::fresh(
		username,
		&reached,
		held.through,
		&access.source(),
		err,
		access.decide,
		&mut |fold| {
			absorbed(held, fold);

			cache::dump::write(access.cache, username, held)
		},
	)
}

pub(super) fn absorbed(held: &mut Held, fold: own::Fold) {
	merge(held.fold.get_or_insert_default(), fold.play);
	held.covered = held.covered.max(fold.covered);
	held.gap.extend(fold.gap);
	held.reached = fold.reached;
	held.through = Some(fold.through);
}

pub(super) fn merge(count: &mut ListenCount, play_list: Vec<own::Play>) {
	for play in play_list {
		let listen = count.entry(play.mbid).or_insert_with(|| Listen {
			artist: play.artist,
			count: 0,
			track: play.track,
		});

		listen.count = listen.count.saturating_add(play.plays);
	}
}
