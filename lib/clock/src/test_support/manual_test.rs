use std::time::{Duration, SystemTime};

use crate::clock::Clock as _;
use crate::test_support::manual::Manual;
use crate::wall::Wall;

fn start() -> SystemTime {
	SystemTime::UNIX_EPOCH
		.checked_add(Duration::from_secs(1_000_000))
		.unwrap()
}

#[test]
fn starts_at_the_given_time() {
	let clock = Manual::at(start());
	assert_eq!(clock.system(), start(), "date is the one given");
	assert_eq!(clock.now(), clock.now(), "instant does not drift");
	assert!(clock.slept().is_empty(), "nothing slept yet");
}

#[test]
fn sleep_advances_now_and_system_together() {
	let clock = Manual::at(start());
	let first = clock.now();
	clock.sleep(Duration::from_secs(5));
	assert_eq!(clock.now().duration_since(first), Duration::from_secs(5));
	assert_eq!(
		clock.system().duration_since(start()).unwrap(),
		Duration::from_secs(5)
	);
}

#[test]
fn records_every_sleep() {
	let clock = Manual::at(start());
	clock.sleep(Duration::from_secs(2));
	clock.sleep(Duration::from_millis(30));
	assert_eq!(
		clock.slept(),
		vec![Duration::from_secs(2), Duration::from_millis(30)]
	);
}

#[test]
fn sleep_never_waits() {
	let clock = Manual::at(start());
	let before = Wall.now();
	clock.sleep(Duration::from_secs(3600));
	assert!(
		Wall.now().duration_since(before) < Duration::from_secs(60),
		"an hour of sleep returned at once"
	);
}

#[test]
fn an_overflowing_sleep_is_recorded_and_leaves_time_unchanged() {
	let clock = Manual::at(start());
	let first = clock.now();
	clock.sleep(Duration::MAX);
	assert_eq!(clock.now(), first, "instant stays when it would overflow");
	assert_eq!(clock.system(), start(), "date stays when it would overflow");
	assert_eq!(clock.slept(), vec![Duration::MAX]);
}
