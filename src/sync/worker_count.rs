use std::{num::NonZeroUsize, thread};

pub(super) fn worker_count() -> NonZeroUsize {
	thread::available_parallelism().unwrap_or(NonZeroUsize::MIN)
}
