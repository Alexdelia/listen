use listen_index::{keep, own};

use crate::ask;

use super::{
	super::{
		cache,
		fetch::{Listen, ListenCount},
	},
	Held,
};

pub(super) fn folded(username: &str, held: &mut Held) -> miette::Result<()> {
	let reached = held.reach().to_string();
	let cache = listen_cache::root()?;

	own::fresh(
		username,
		&reached,
		held.through,
		&listen_index::Source {
			cache: &cache,
			clock: &listen_clock::Wall,
			keep: keep::requested(),
			over: listen_index::OVER,
			run: &listen_process::System,
		},
		&mut listen_terminal::Complaint,
		&ask::Terminal(console::Term::stderr()),
		&mut |fold| {
			absorbed(held, fold);

			cache::dump::write(&cache, username, held)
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

pub(super) fn merge(count: &mut ListenCount, play: Vec<own::Play>) {
	for play in play {
		let listen = count.entry(play.mbid).or_insert_with(|| Listen {
			count: 0,
			track: play.track,
			artist: play.artist,
		});

		listen.count = listen.count.saturating_add(play.plays);
	}
}
