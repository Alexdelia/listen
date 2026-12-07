use std::sync::{
	Mutex, PoisonError,
	atomic::{AtomicUsize, Ordering},
};

use miette::miette;

use super::{
	each::{AT_ONCE, IN_HAND},
	pipe::{AHEAD, piped},
};

const CHAIN: usize = 20;

fn stopped() -> miette::Result<()> {
	Err(miette!("stopped"))
}

fn step_list(count: usize) -> Vec<usize> {
	(0..count).collect()
}

fn keep(held: &Mutex<Vec<usize>>, step: usize) {
	held.lock()
		.unwrap_or_else(PoisonError::into_inner)
		.push(step);
}

fn taken(held: &Mutex<Vec<usize>>) -> Vec<usize> {
	held.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

#[test]
fn every_step_is_produced_then_consumed_in_the_order_it_was_given() {
	let produced = Mutex::new(Vec::new());
	let consumed = Mutex::new(Vec::new());

	piped(
		&step_list(5),
		&|step| {
			keep(&produced, *step);

			Ok(())
		},
		&mut |step| {
			keep(&consumed, *step);

			Ok(())
		},
	)
	.unwrap();

	assert_eq!(taken(&produced), vec![0, 1, 2, 3, 4]);
	assert_eq!(taken(&consumed), vec![0, 1, 2, 3, 4]);
}

#[test]
fn producing_runs_ahead_of_consuming_but_never_far_ahead() {
	let ahead = AtomicUsize::new(0);
	let seen = Mutex::new(Vec::new());

	piped(
		&step_list(CHAIN),
		&|_| {
			keep(&seen, ahead.fetch_add(1, Ordering::SeqCst) + 1);

			Ok(())
		},
		&mut |_| {
			assert!(ahead.fetch_sub(1, Ordering::SeqCst) > 0);

			Ok(())
		},
	)
	.unwrap();

	let peak = u64::try_from(taken(&seen).into_iter().max().unwrap()).unwrap();
	assert_eq!(u64::try_from(AHEAD + 1).unwrap(), IN_HAND);
	assert!(peak <= IN_HAND + 1, "{peak}");
	assert!(
		peak < AT_ONCE,
		"{peak} archive at once, and the one unpacking beside them, outgrows what is reserved"
	);
}

#[test]
fn a_step_that_cannot_be_produced_stops_the_chain() {
	let consumed = Mutex::new(Vec::new());

	let done = piped(
		&step_list(CHAIN),
		&|step| {
			if *step == 2 {
				return stopped();
			}

			Ok(())
		},
		&mut |step| {
			keep(&consumed, *step);

			Ok(())
		},
	);

	assert!(done.is_err());
	assert!(taken(&consumed).iter().all(|step| *step < 2));
}

#[test]
fn a_step_that_cannot_be_consumed_stops_the_producer_too() {
	let produced = Mutex::new(Vec::new());

	let done = piped(
		&step_list(CHAIN),
		&|step| {
			keep(&produced, *step);

			Ok(())
		},
		&mut |_| stopped(),
	);

	assert!(done.is_err());
	assert!(
		taken(&produced).len() < CHAIN,
		"the producer kept going with nowhere to send"
	);
}

#[test]
fn what_a_failed_step_said_is_what_comes_back() {
	let error = piped(&step_list(1), &|_| stopped(), &mut |_| Ok(()))
		.err()
		.unwrap();

	assert_eq!(error.to_string(), "stopped");
}

#[test]
fn an_empty_chain_is_not_an_error() {
	piped(&step_list(0), &|_| Ok(()), &mut |_| Ok(())).unwrap();
}
