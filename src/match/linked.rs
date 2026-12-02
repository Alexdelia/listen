use std::collections::HashSet;

use super::{find::Found, redirect, verify};

pub(super) enum Linked {
	Song(Found),
	Replacement(Found),
	Video,
	Dead,
}

pub(super) enum Seen {
	Song(verify::Info),
	Video,
	Gone { replacement: Option<String> },
}

pub(super) fn resolve(ids: Vec<String>) -> miette::Result<Linked> {
	resolve_with(ids, see)
}

fn see(id: &str) -> miette::Result<Seen> {
	Ok(match verify::verify(id)? {
		Some(info) if info.is_song() => Seen::Song(info),
		Some(_video) => Seen::Video,
		None => Seen::Gone {
			replacement: redirect::resolve(id)?,
		},
	})
}

pub(super) fn resolve_with<F>(ids: Vec<String>, mut see: F) -> miette::Result<Linked>
where
	F: FnMut(&str) -> miette::Result<Seen>,
{
	let mut dead = HashSet::new();
	let mut fallback = Linked::Dead;

	for id in ids {
		if dead.contains(&id) {
			continue;
		}

		match follow(&id, &mut dead, &mut see)? {
			Linked::Video => fallback = Linked::Video,
			Linked::Dead => {}
			song => return Ok(song),
		}
	}

	Ok(fallback)
}

fn follow<F>(listed: &str, dead: &mut HashSet<String>, see: &mut F) -> miette::Result<Linked>
where
	F: FnMut(&str) -> miette::Result<Seen>,
{
	let mut id = listed.to_string();

	loop {
		match see(&id)? {
			Seen::Song(info) => {
				let found = Found {
					url: verify::watch(&id),
					info,
				};

				return Ok(if id == listed {
					Linked::Song(found)
				} else {
					Linked::Replacement(found)
				});
			}
			Seen::Video => return Ok(Linked::Video),
			Seen::Gone { replacement } => {
				dead.insert(id);

				match replacement {
					Some(replacement) if !dead.contains(&replacement) => id = replacement,
					_ => return Ok(Linked::Dead),
				}
			}
		}
	}
}
