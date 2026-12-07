use std::{
	io::Write as _,
	time::{Duration, SystemTime},
};

use listen_process::Call;

use crate::world::test_support::in_memory;

#[test]
fn an_in_memory_world_keeps_what_it_writes_to_out_apart_from_what_it_writes_to_err() {
	let (mut world, heard) = in_memory();

	world.out.write_all(b"to out").unwrap();
	world.err.write_all(b"to err").unwrap();

	assert_eq!(heard.out.text(), "to out");
	assert_eq!(heard.err.text(), "to err");
}

#[test]
fn an_in_memory_clock_stands_at_the_epoch_and_sleeps_without_waiting() {
	let (world, _heard) = in_memory();

	world.clock.sleep(Duration::from_secs(3600));

	assert_eq!(
		world.clock.system(),
		SystemTime::UNIX_EPOCH + Duration::from_secs(3600)
	);
}

#[test]
fn an_in_memory_runner_has_no_reply_for_any_call() {
	let (world, _heard) = in_memory();

	let error = world.run.status(&Call::new("anything")).unwrap_err();

	assert_eq!(error.to_string(), "no reply left for anything");
}

#[test]
fn an_in_memory_endpoint_points_at_a_loopback_port_nothing_answers_on() {
	let (world, _heard) = in_memory();

	assert_eq!(world.endpoint.musicbrainz_web, "http://127.0.0.1:1");
	assert!(!world.endpoint.musicbrainz_https);
}

#[test]
fn an_in_memory_term_reads_nothing_and_shows_nothing() {
	let (world, _heard) = in_memory();

	assert!(!world.term.is_term());
}

#[test]
fn an_in_memory_bar_term_shows_nothing() {
	let (world, _heard) = in_memory();

	assert!(!world.bar.is_term());
}
