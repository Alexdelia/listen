use std::{
	sync::Arc,
	time::{Duration, SystemTime},
};

use listen_clock::test_support::Manual;

use crate::{
	hold::{hold, host, left},
	http_agent::agent_on,
};

fn clock() -> Manual {
	Manual::at(SystemTime::UNIX_EPOCH)
}

#[test]
fn a_host_nothing_was_asked_of_has_nothing_left_to_wait_out() {
	assert_eq!(left(&clock(), "nothing.asked.test"), None);
}

#[test]
fn the_wait_a_service_asked_for_is_left_to_wait_out_under_its_host() {
	let clock = clock();

	hold(
		&clock,
		"https://asked.test/ws/2/rating?client=x",
		Duration::from_secs(30),
	);

	let left = left(&clock, "asked.test").expect("the wait just recorded stands");

	assert_eq!(left, Duration::from_secs(30));
}

#[test]
fn a_wait_asked_of_one_host_leaves_every_other_host_alone() {
	let clock = clock();

	hold(
		&clock,
		"https://alone.test/ws/2/rating",
		Duration::from_secs(30),
	);

	assert_eq!(left(&clock, "beside.alone.test"), None);
}

#[test]
fn a_shorter_wait_does_not_cut_the_longer_one_already_standing_short() {
	let clock = clock();

	hold(&clock, "https://longest.test", Duration::from_secs(60));
	hold(&clock, "https://longest.test", Duration::from_secs(1));

	let left = left(&clock, "longest.test").expect("the longer wait stands");

	assert!(left > Duration::from_secs(30));
}

#[test]
fn a_longer_wait_takes_over_the_shorter_one_already_standing() {
	let clock = clock();

	hold(&clock, "https://longer.test", Duration::from_secs(1));
	hold(&clock, "https://longer.test", Duration::from_secs(60));

	let left = left(&clock, "longer.test").expect("the longer wait stands");

	assert!(left > Duration::from_secs(30));
}

#[test]
fn a_wait_that_has_run_out_leaves_nothing_to_wait_out() {
	let clock = clock();

	hold(&clock, "https://ran.out.test", Duration::ZERO);

	assert_eq!(left(&clock, "ran.out.test"), None);
}

#[test]
fn a_url_no_host_can_be_read_out_of_holds_nothing() {
	let clock = clock();

	hold(&clock, "not a url at all", Duration::from_secs(30));
	hold(&clock, "/a/path/alone", Duration::from_secs(30));

	assert_eq!(left(&clock, "not a url at all"), None);
	assert_eq!(left(&clock, ""), None);
	assert_eq!(left(&clock, "/a/path/alone"), None);
}

#[test]
fn an_overflowing_wait_holds_nothing() {
	let clock = clock();

	hold(&clock, "https://overflowing.test", Duration::MAX);

	assert_eq!(left(&clock, "overflowing.test"), None);
}

#[test]
fn every_request_the_agent_makes_waits_out_the_wait_standing_on_its_host() {
	let wait = Duration::from_millis(500);
	let clock = Arc::new(clock());
	let handle = Arc::clone(&clock);
	let agent = agent_on(handle);

	hold(clock.as_ref(), "http://127.0.0.2:1", wait);
	let refused = agent.get("http://127.0.0.2:1/").call();

	assert!(matches!(refused, Err(ureq::Error::Io(_))));
	assert_eq!(clock.slept(), [wait]);
}

#[test]
fn a_request_to_a_host_nothing_was_asked_of_does_not_wait() {
	let clock = Arc::new(clock());
	let handle = Arc::clone(&clock);
	let agent = agent_on(handle);

	let refused = agent.get("http://127.0.0.3:1/").call();

	assert!(matches!(refused, Err(ureq::Error::Io(_))));
	assert_eq!(clock.slept(), Vec::<Duration>::new());
}

#[test]
fn a_request_with_no_host_goes_through_the_gate_without_waiting() {
	let clock = Arc::new(clock());
	let handle = Arc::clone(&clock);
	let agent = agent_on(handle);

	let refused = agent.get("/no/host/here").call();

	assert!(matches!(refused, Err(ureq::Error::BadUri(_))));
	assert_eq!(clock.slept(), Vec::<Duration>::new());
}

#[test]
fn the_host_a_wait_is_recorded_under_is_the_one_the_gate_reads_off_a_request() {
	assert_eq!(
		host("https://musicbrainz.org/ws/2/rating?client=x").as_deref(),
		Some("musicbrainz.org")
	);
	assert_eq!(
		host("https://api.listenbrainz.org/1/submit-listens").as_deref(),
		Some("api.listenbrainz.org")
	);
}
