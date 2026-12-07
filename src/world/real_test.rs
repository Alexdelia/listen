use std::{io::Write as _, time::SystemTime};

use crate::{endpoint::Endpoint, world};

#[test]
fn main_wires_the_real_world() {
	let mut world = world::real();

	world.out.flush().unwrap();
	world.err.flush().unwrap();
}

#[test]
fn the_real_world_reads_the_wall_clock() {
	let world = world::real();

	assert!(world.clock.system() > SystemTime::UNIX_EPOCH);
}

#[test]
fn the_real_world_talks_to_the_real_remotes() {
	let world = world::real();
	let real = Endpoint::real();

	assert_eq!(world.endpoint.listenbrainz_api, real.listenbrainz_api);
	assert_eq!(world.endpoint.musicbrainz_web, real.musicbrainz_web);
	assert!(world.endpoint.musicbrainz_https);
}

#[test]
fn the_real_world_prompts_on_stderr() {
	let world = world::real();

	assert!(matches!(world.term.target(), console::TermTarget::Stderr));
}

#[test]
fn the_real_world_draws_its_bars_on_stderr() {
	let world = world::real();

	assert!(matches!(world.bar.target(), console::TermTarget::Stderr));
}
