use std::sync::atomic::{AtomicUsize, Ordering};

use indicatif::ProgressBar;
use miette::miette;

use crate::build::scan::lane::Lane;

fn lane(width: usize) -> Lane {
	let db = duckdb::Connection::open_in_memory().unwrap_or_else(|_| unreachable!());

	Lane::of(db, width).unwrap_or_else(|_| unreachable!())
}

fn bar() -> ProgressBar {
	ProgressBar::hidden()
}

#[test]
fn every_unit_is_run() {
	let lane = lane(4);
	let unit: Vec<usize> = (0..32).collect();
	let run = AtomicUsize::new(0);

	let done = lane.spread(&unit, &bar(), |_, _| {
		run.fetch_add(1, Ordering::Relaxed);

		Ok(())
	});

	assert!(done.is_ok());
	assert_eq!(run.load(Ordering::Relaxed), 32);
}

#[test]
fn no_more_units_run_at_once_than_there_are_lanes() {
	let lane = lane(3);
	let unit: Vec<usize> = (0..24).collect();
	let running = AtomicUsize::new(0);
	let peak = AtomicUsize::new(0);

	let _ = lane.spread(&unit, &bar(), |_, _| {
		let at_once = running.fetch_add(1, Ordering::SeqCst) + 1;
		peak.fetch_max(at_once, Ordering::SeqCst);
		std::thread::sleep(std::time::Duration::from_millis(1));
		running.fetch_sub(1, Ordering::SeqCst);

		Ok(())
	});

	assert!(peak.load(Ordering::SeqCst) <= 3, "{peak:?}");
}

#[test]
fn what_one_unit_said_when_it_failed_fails_the_spread() {
	let lane = lane(2);
	let unit: Vec<usize> = (0..8).collect();

	let said = lane
		.spread(&unit, &bar(), |_, unit| {
			if *unit == 5 {
				return Err(miette!("unit 5 failed"));
			}

			Ok(())
		})
		.err()
		.map(|e| format!("{e:?}"))
		.unwrap_or_default();

	assert!(said.contains("unit 5 failed"), "{said}");
}

#[test]
fn a_lane_is_handed_back_once_its_unit_is_done() {
	let lane = lane(1);
	let unit: Vec<usize> = (0..4).collect();

	assert!(lane.spread(&unit, &bar(), |_, _| Ok(())).is_ok());
	assert_eq!(lane.pool().len(), 1);
}
