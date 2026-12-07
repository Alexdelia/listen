use std::sync::{
	Barrier,
	atomic::{AtomicUsize, Ordering},
};

use indicatif::ProgressBar;
use miette::miette;

use crate::build::scan::lane::Lane;

const LANE: usize = 3;
const GROUP: usize = 8;
const UNIT: usize = 24;

fn lane(width: usize) -> Lane {
	let db = duckdb::Connection::open_in_memory().unwrap();

	Lane::of(db, width).unwrap()
}

fn bar() -> ProgressBar {
	ProgressBar::hidden()
}

#[test]
fn every_unit_is_run() {
	let lane = lane(4);
	let unit: Vec<usize> = (0..32).collect();
	let run = AtomicUsize::new(0);

	lane.spread(&unit, &bar(), |_, _| {
		assert!(run.fetch_add(1, Ordering::Relaxed) < 32);

		Ok(())
	})
	.unwrap();

	assert_eq!(run.load(Ordering::Relaxed), 32);
}

#[test]
fn no_more_units_run_at_once_than_there_are_lanes() {
	let lane = lane(LANE);
	let unit: Vec<usize> = (0..UNIT).collect();
	let running = AtomicUsize::new(0);
	let together = Barrier::new(LANE);
	let group = AtomicUsize::new(0);

	lane.spread(&unit, &bar(), |_, _| {
		let at_once = running.fetch_add(1, Ordering::SeqCst).saturating_add(1);
		assert!(at_once <= LANE, "{at_once} units ran at once");
		if together.wait().is_leader() {
			assert!(group.fetch_add(1, Ordering::SeqCst) < GROUP);
		}
		assert!(running.fetch_sub(1, Ordering::SeqCst) >= 1);

		Ok(())
	})
	.unwrap();

	assert_eq!(group.load(Ordering::SeqCst), GROUP);
}

#[test]
fn what_one_unit_said_when_it_failed_fails_the_spread() {
	let lane = lane(2);
	let unit: Vec<usize> = (0..8).collect();

	let failure = lane
		.spread(&unit, &bar(), |_, each| {
			if *each == 5 {
				return Err(miette!("unit 5 failed"));
			}

			Ok(())
		})
		.unwrap_err();

	assert!(format!("{failure:?}").contains("unit 5 failed"));
}

#[test]
fn a_lane_is_handed_back_once_its_unit_is_done() {
	let lane = lane(2);
	let unit: Vec<usize> = (0..4).collect();

	lane.spread(&unit, &bar(), |_, _| Ok(())).unwrap();

	let both = lane.with(|first| {
		lane.with(|second| {
			(
				first.query_row("select 1", [], |row| row.get::<_, i64>(0)),
				second.query_row("select 2", [], |row| row.get::<_, i64>(0)),
			)
		})
	});
	assert_eq!(both, (Ok(1), Ok(2)));
}

#[test]
fn a_lane_whose_unit_died_holding_it_is_still_handed_back() {
	let lane = lane(1);
	let unit: Vec<usize> = (0..2).collect();

	let failure = lane
		.spread(&unit, &bar(), |_, each| {
			assert!(*each != 0, "unit 0 died");

			Ok(())
		})
		.unwrap_err();

	assert!(format!("{failure:?}").contains("a stage died"));
	let one = lane.with(|db| db.query_row("select 1", [], |row| row.get::<_, i64>(0)));
	assert_eq!(one, Ok(1));
}

#[test]
fn a_lane_asked_for_no_width_still_holds_one_connection() {
	let lane = lane(0);

	let one = lane.with(|db| db.query_row("select 1", [], |row| row.get::<_, i64>(0)));

	assert_eq!(one, Ok(1));
}

#[test]
fn as_many_units_run_at_once_as_the_lane_was_asked_for() {
	let lane = lane(4);
	let unit: Vec<usize> = (0..4).collect();
	let together = Barrier::new(4);
	let leader = AtomicUsize::new(0);

	lane.spread(&unit, &bar(), |_, _| {
		if together.wait().is_leader() {
			assert_eq!(leader.fetch_add(1, Ordering::SeqCst), 0);
		}

		Ok(())
	})
	.unwrap();

	assert_eq!(leader.load(Ordering::SeqCst), 1);
}
