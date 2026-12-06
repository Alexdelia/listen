use std::{
	iter,
	num::NonZeroUsize,
	sync::{Arc, Condvar, Mutex, MutexGuard},
	time::Duration,
};

use smol::block_on;

use super::executor_pool::pooled;

const WORKER: NonZeroUsize = NonZeroUsize::new(3).expect("3 is not 0");
const PATIENCE: Duration = Duration::from_secs(10);

#[derive(Default)]
struct Meeting {
	arrived: Mutex<usize>,
	woken: Condvar,
}

impl Meeting {
	fn arrive(&self) -> MutexGuard<'_, usize> {
		let mut arrived = self.arrived.lock().expect("the count is never poisoned");
		*arrived = arrived.saturating_add(1);
		self.woken.notify_all();
		arrived
	}

	fn met_every_other(&self) -> bool {
		let (held, wait) = self
			.woken
			.wait_timeout_while(self.arrive(), PATIENCE, |count| *count < WORKER.get())
			.expect("the count is never poisoned");
		drop(held);

		!wait.timed_out()
	}
}

#[test]
fn every_worker_runs_a_blocking_task_at_the_same_time() {
	let meeting = Arc::new(Meeting::default());

	let met_list = pooled(WORKER, |executor| {
		let task_list = iter::repeat_with(|| {
			let attendee = Arc::clone(&meeting);
			executor.spawn(async move { attendee.met_every_other() })
		})
		.take(WORKER.get())
		.collect::<Vec<_>>();

		block_on(async {
			let mut met_list = Vec::new();
			for task in task_list {
				met_list.push(task.await);
			}
			met_list
		})
	});

	assert_eq!(met_list, vec![true; WORKER.get()]);
}

#[test]
fn the_plan_output_comes_back_once_the_worker_list_stopped() {
	assert_eq!(pooled(WORKER, |_| 7_u8), 7);
}
