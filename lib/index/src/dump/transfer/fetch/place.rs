use std::{fs, ops::Range, path::Path};

use super::{
	super::{
		part::{self, Part},
		plan,
		state::{self, State},
	},
	Fetch,
};

pub(super) fn adopted(
	fetch: &Fetch<'_>,
	path: &Path,
	part_list: &[Part],
	mut state: State,
) -> miette::Result<State> {
	let Some(part) = part_list.first() else {
		return Ok(state);
	};
	let kept = part::adopt(fetch.into, part)?;

	if let Some(saved) = state.part_list.first_mut() {
		saved.synced = kept;
	}

	state::save(path, &state)?;

	Ok(state)
}

pub(super) fn discard(archive: &Path, state: &State) {
	for part in part::of(archive, &spans(state)) {
		drop(fs::remove_file(&part.path));
	}
	drop(fs::remove_file(part::beside(archive, ".assembling")));
	drop(fs::remove_file(state::path(archive)));
}

pub(super) fn held(part_list: &[Part]) -> u64 {
	part_list.iter().map(Part::len).fold(0, u64::saturating_add)
}

pub(super) fn loaded(fetch: &Fetch<'_>, path: &Path) -> miette::Result<(State, bool)> {
	let Some(state) = state::load(path)? else {
		return Ok((State::new(fetch.url, fetch.size, fetch.shape), true));
	};

	if state.matches(fetch.url, fetch.size) {
		return Ok((state, false));
	}

	discard(fetch.into, &state);

	Ok((State::new(fetch.url, fetch.size, fetch.shape), true))
}

pub(super) fn resumed(path: &Path, part_list: &[Part], mut state: State) -> miette::Result<State> {
	for (part, saved) in part_list.iter().zip(state.part_list.iter_mut()) {
		let synced = saved.synced.min(part.len());

		part.truncate(synced)?;
		saved.synced = synced;
	}

	state::save(path, &state)?;

	Ok(state)
}

pub(super) fn settled(fetch: &Fetch<'_>) -> bool {
	let Ok(meta) = fs::metadata(fetch.into) else {
		return false;
	};

	if meta.len() != fetch.size {
		return false;
	}

	for part in part::of(fetch.into, &plan::split(fetch.size, fetch.shape)) {
		drop(fs::remove_file(&part.path));
	}
	drop(fs::remove_file(part::beside(fetch.into, ".assembling")));
	drop(fs::remove_file(state::path(fetch.into)));

	true
}

pub(super) fn spans(state: &State) -> Vec<Range<u64>> {
	state
		.part_list
		.iter()
		.map(|saved| saved.start..saved.end)
		.collect()
}
