use std::time::{Duration, Instant};

use crate::progress::eta::Eta;

fn after(second: u64, done: u64) -> Eta {
	let start = Instant::now();

	Eta {
		start,
		last: start + Duration::from_secs(second),
		done,
	}
}

#[test]
fn what_is_left_is_what_the_finished_steps_took() {
	assert_eq!(
		after(60, 4).left(Some(48), 4),
		Some(Duration::from_mins(11))
	);
}

#[test]
fn a_stage_that_finished_nothing_yet_cannot_say_when_it_ends() {
	assert_eq!(after(600, 0).left(Some(48), 0), None);
	assert_eq!(Eta::new().left(Some(48), 0), None);
}

#[test]
fn a_stage_with_nothing_left_ends_now() {
	assert_eq!(after(60, 48).left(Some(48), 48), Some(Duration::ZERO));
}

#[test]
fn a_finished_stage_ends_now_even_though_its_last_step_went_unrecorded() {
	assert_eq!(after(60, 2).left(Some(4), 4), Some(Duration::ZERO));
}

#[test]
fn how_fast_it_goes_is_read_off_the_recorded_steps_and_how_far_off_the_live_one() {
	assert_eq!(
		after(60, 2).left(Some(48), 3),
		Some(Duration::from_secs(45 * 30))
	);
}

#[test]
fn a_stage_measured_in_bytes_projects_off_the_bytes_it_saw() {
	const GIB: u64 = 1 << 30;

	assert_eq!(
		after(60, 2 * GIB).left(Some(6 * GIB), 2 * GIB),
		Some(Duration::from_mins(2))
	);
}

#[test]
fn a_stage_that_only_moves_in_bursts_keeps_the_pace_of_the_whole_stage() {
	const GIB: u64 = 1 << 30;

	let bursty = after(300, GIB);
	let steady = after(150, GIB);

	assert_eq!(
		bursty.left(Some(3 * GIB), GIB),
		Some(Duration::from_mins(10))
	);
	assert_eq!(
		steady.left(Some(3 * GIB), GIB),
		Some(Duration::from_mins(5))
	);
}

#[test]
fn a_stage_of_unknown_length_cannot_say_when_it_ends() {
	assert_eq!(after(60, 4).left(None, 4), None);
}

#[test]
fn the_time_a_stage_spent_waiting_on_its_first_step_is_not_counted_against_it() {
	let waited = after(60, 4);
	let hurried = Eta {
		start: waited.start,
		last: waited.last,
		done: 8,
	};

	assert!(hurried.left(Some(48), 8) < waited.left(Some(48), 4));
}
