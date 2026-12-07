use std::{num::NonZeroUsize, thread};

use smol::{Executor, block_on, channel};

pub(super) fn pooled<T>(worker: NonZeroUsize, plan: impl FnOnce(&Executor<'static>) -> T) -> T {
	let executor = Executor::new();
	let (stop, stopped) = channel::bounded::<()>(1);

	thread::scope(|scope| {
		for _ in 0..worker.get() {
			drop(scope.spawn(|| block_on(executor.run(stopped.recv()))));
		}
		let output = plan(&executor);
		drop(stop);
		output
	})
}
