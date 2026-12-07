use std::time::SystemTime;

use indicatif::{ProgressBar, ProgressDrawTarget};
use listen_clock::test_support::Manual;

use crate::{
	progress::{
		Measure,
		bar::{WAITING_TIME, started, waiting_bar},
	},
	test_support::recording_term::RecordingTerm,
};

fn drawn(term: &RecordingTerm) -> ProgressBar {
	ProgressBar::with_draw_target(
		Some(8),
		ProgressDrawTarget::term_like(Box::new(term.clone())),
	)
}

#[test]
fn a_waiting_stage_lines_up_with_a_running_one() {
	assert_eq!(WAITING_TIME.len(), "00:00|00:00".len());
}

#[test]
fn a_started_stage_shows_its_title_whatever_it_measures() {
	let clock = Manual::at(SystemTime::UNIX_EPOCH);

	for measure in [Measure::Step(8), Measure::Byte(8)] {
		let term = RecordingTerm::default();
		let bar = drawn(&term);

		started(&clock, &bar, "fetch", measure).unwrap();
		bar.force_draw();
		bar.disable_steady_tick();

		let line = term.last().unwrap();
		assert!(line.contains("fetch"), "{line}");
	}
}

#[test]
fn a_waiting_stage_has_the_length_of_its_measure() {
	for measure in [Measure::Step(8), Measure::Byte(8)] {
		let bar = waiting_bar(measure, "fetch").unwrap();

		assert_eq!(bar.length(), Some(8));
		assert!(!bar.is_finished());
	}
}

#[test]
fn a_title_the_bar_cannot_be_templated_with_is_refused() {
	let clock = Manual::at(SystemTime::UNIX_EPOCH);
	let bar = ProgressBar::hidden();

	let waiting = waiting_bar(Measure::Step(8), "}").unwrap_err();
	let running = started(&clock, &bar, "}", Measure::Step(8)).unwrap_err();

	assert_eq!(waiting.to_string(), "failed to create progress style");
	assert_eq!(running.to_string(), "failed to create progress style");
}
