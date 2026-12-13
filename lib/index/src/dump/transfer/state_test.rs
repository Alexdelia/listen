use std::path::Path;

use crate::test_support::scratch;

use super::{state, state::State, test_support::SMALL};

#[test]
fn a_state_holds_a_part_for_every_span() {
	let state = State::new("http://host/a.tar", 25, SMALL);

	assert_eq!(
		state
			.part_list
			.iter()
			.map(|saved| (saved.start, saved.end, saved.synced))
			.collect::<Vec<_>>(),
		[(0, 9, 0), (9, 18, 0), (18, 25, 0)]
	);
}

#[test]
fn a_state_matches_the_url_and_size_it_was_written_for() {
	let state = State::new("http://host/a.tar", 25, SMALL);

	assert!(state.matches("http://host/a.tar", 25));
	assert!(!state.matches("http://host/b.tar", 25));
	assert!(!state.matches("http://host/a.tar", 26));
}

#[test]
fn a_state_reads_back_what_was_written() {
	let dir = scratch::of("transfer_state", "roundtrip");
	let path = dir.join("a.tar.parts.json");
	let state = State::new("http://host/a.tar", 25, SMALL);

	state::save(&path, &state).unwrap();

	assert_eq!(state::load(&path).unwrap(), Some(state));
	assert!(!dir.join("a.tar.parts.json.tmp").exists());
}

#[test]
fn a_state_never_written_is_absent() {
	let dir = scratch::of("transfer_state", "absent");

	assert_eq!(state::load(&dir.join("a.tar.parts.json")).unwrap(), None);
}

#[test]
fn a_state_is_named_beside_the_archive() {
	assert_eq!(
		state::path(Path::new("/cache/dump/a.tar")),
		Path::new("/cache/dump/a.tar.parts.json")
	);
}
