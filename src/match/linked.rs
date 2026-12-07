use std::collections::HashSet;

use super::{find::Found, lookup::Lookup, redirect, verify};

pub(super) enum Linked {
	Dead,
	Replacement(Found),
	Song(Found),
	Video,
}

pub(super) enum Seen {
	Gone { replacement: Option<String> },
	Song(verify::Info),
	Video,
}

type See<'see> = dyn FnMut(&str) -> miette::Result<Seen> + 'see;

pub(super) fn resolve(lookup: &Lookup<'_>, ids: Vec<String>) -> miette::Result<Linked> {
	resolve_with(ids, &mut |id| see(lookup, id))
}

fn see(lookup: &Lookup<'_>, id: &str) -> miette::Result<Seen> {
	Ok(match verify::verify(lookup.run, id)? {
		Some(info) if info.is_song() => Seen::Song(info),
		Some(_video) => Seen::Video,
		None => Seen::Gone {
			replacement: redirect::resolve(lookup.agent, lookup.endpoint, id)?,
		},
	})
}

pub(super) fn resolve_with(ids: Vec<String>, see: &mut See<'_>) -> miette::Result<Linked> {
	let mut dead = HashSet::new();
	let mut fallback = Linked::Dead;

	for id in ids {
		if dead.contains(&id) {
			continue;
		}

		match follow(&id, &mut dead, see)? {
			Linked::Video => fallback = Linked::Video,
			Linked::Dead => {}
			song @ (Linked::Song(_) | Linked::Replacement(_)) => return Ok(song),
		}
	}

	Ok(fallback)
}

fn follow(listed: &str, dead: &mut HashSet<String>, see: &mut See<'_>) -> miette::Result<Linked> {
	let mut id = listed.to_owned();

	loop {
		match see(&id)? {
			Seen::Song(info) => return Ok(found(listed, &id, info)),
			Seen::Video => return Ok(Linked::Video),
			Seen::Gone { replacement } => {
				let _: bool = dead.insert(id);

				match replacement {
					Some(next) if !dead.contains(&next) => id = next,
					_ => return Ok(Linked::Dead),
				}
			}
		}
	}
}

fn found(listed: &str, id: &str, info: verify::Info) -> Linked {
	let found = Found {
		info,
		url: verify::watch(id),
	};

	if id == listed {
		Linked::Song(found)
	} else {
		Linked::Replacement(found)
	}
}
