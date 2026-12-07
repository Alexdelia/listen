use std::time::{Duration, SystemTime};

use crate::clock::Clock as _;
use crate::wall::Wall;

#[test]
fn now_moves_forward_across_a_sleep() {
	let wait = Duration::from_millis(1);
	let before = Wall.now();
	Wall.sleep(wait);
	let after = Wall.now();
	assert!(
		after.duration_since(before) >= wait,
		"sleep lasted at least its wait"
	);
}

#[test]
fn system_time_is_after_the_epoch() {
	assert!(
		Wall.system().duration_since(SystemTime::UNIX_EPOCH).is_ok(),
		"system time is past the epoch"
	);
}
