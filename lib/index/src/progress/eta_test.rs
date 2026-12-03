use std::time::{Duration, Instant, SystemTime};

use indicatif::{ProgressBar, ProgressDrawTarget, ProgressStyle};
use listen_clock::{Clock as _, test_support::Manual};

use crate::{
	progress::eta::{Eta, KEY},
	test_support::recording_term::RecordingTerm,
};

fn start() -> Instant {
	Manual::at(SystemTime::UNIX_EPOCH).now()
}

fn after(second: u64, done: u64) -> Eta {
	let start = start();

	Eta {
		start,
		last: start.checked_add(Duration::from_secs(second)).unwrap(),
		done,
	}
}

fn style(eta: Eta) -> ProgressStyle {
	ProgressStyle::with_template(&format!("{{{KEY}}}"))
		.unwrap()
		.with_key(KEY, eta)
}

fn drawn(term: &RecordingTerm, style: ProgressStyle) -> ProgressBar {
	let bar = ProgressBar::with_draw_target(
		Some(48),
		ProgressDrawTarget::term_like(Box::new(term.clone())),
	);
	bar.set_style(style);

	bar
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
	assert_eq!(Eta::new(start()).left(Some(48), 0), None);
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
fn a_projection_longer_than_a_duration_can_hold_is_no_projection() {
	assert_eq!(after(1 << 40, 1).left(Some(48), 0), None);
}

#[test]
fn a_projection_too_big_to_compute_is_no_projection() {
	assert_eq!(after(1 << 62, 1).left(Some(u64::MAX), 0), None);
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

#[test]
fn a_stage_starts_counting_from_the_instant_it_is_given() {
	let at = start();
	let eta = Eta::new(at);

	assert_eq!((eta.start, eta.last, eta.done), (at, at, 0));
}

#[test]
fn a_stage_that_has_not_moved_shows_a_dash() {
	let term = RecordingTerm::default();
	let bar = drawn(&term, style(Eta::new(start())));

	bar.force_draw();

	assert_eq!(term.last(), Some("-".to_owned()));
}

#[test]
fn a_stage_that_moved_shows_how_long_is_left() {
	let term = RecordingTerm::default();
	let bar = drawn(&term, style(after(60, 4)));

	bar.set_position(4);
	bar.force_draw();

	assert_eq!(term.last(), Some("11m".to_owned()));
}

#[test]
fn a_stage_that_ticks_records_the_step_it_reached() {
	let term = RecordingTerm::default();
	let bar = drawn(&term, style(Eta::new(start())));

	bar.set_position(4);
	bar.force_draw();

	let shown = term.last().unwrap();
	assert!(
		shown.starts_with(|digit: char| digit.is_ascii_digit()),
		"{shown}"
	);
	assert!(
		shown.ends_with(|letter: char| letter.is_ascii_alphabetic()),
		"{shown}"
	);
}

#[test]
fn a_stage_that_is_reset_forgets_the_steps_it_had_recorded() {
	let term = RecordingTerm::default();
	let bar = drawn(&term, style(after(60, 4)));
	bar.set_position(4);
	bar.force_draw();
	assert_eq!(term.last(), Some("11m".to_owned()));

	bar.reset();
	bar.force_draw();

	assert_eq!(term.last(), Some("-".to_owned()));
}

#[test]
fn a_cloned_style_keeps_the_pace_it_had() {
	let original = style(after(60, 4));
	let cloned_term = RecordingTerm::default();
	let cloned = drawn(&cloned_term, original.clone());
	let original_term = RecordingTerm::default();
	let kept = drawn(&original_term, original);

	for bar in [&cloned, &kept] {
		bar.set_position(4);
		bar.force_draw();
	}

	assert_eq!(cloned_term.last(), Some("11m".to_owned()));
	assert_eq!(original_term.last(), Some("11m".to_owned()));
}
