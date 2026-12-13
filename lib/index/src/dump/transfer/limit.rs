use std::sync::{Condvar, LazyLock, Mutex, MutexGuard, PoisonError};

pub(super) const CAP: usize = 6;
pub(super) const RAMP: usize = 24;

#[derive(Debug)]
struct Inner {
	cap: usize,
	good: usize,
	running: usize,
	streak: usize,
}

impl Inner {
	fn lower(&mut self) {
		self.cap = self.cap.saturating_div(2).max(1_usize);
	}
}

#[derive(Debug)]
pub(super) struct Limit {
	free: Condvar,
	inner: Mutex<Inner>,
}

impl Limit {
	pub(super) fn acquire(&self) -> Slot<'_> {
		let mut held = lock(&self.inner);

		while held.running >= held.cap {
			held = self.free.wait(held).unwrap_or_else(PoisonError::into_inner);
		}

		held.running = held.running.saturating_add(1);
		drop(held);

		Slot { limit: self }
	}

	fn release(&self) {
		let mut held = lock(&self.inner);

		held.running = held.running.saturating_sub(1);
		drop(held);

		self.free.notify_all();
	}

	pub(super) fn settled(&self) {
		let mut held = lock(&self.inner);

		held.streak = 0;
		held.good = held.good.saturating_add(1);

		if held.good >= RAMP && held.cap < CAP {
			held.cap = held.cap.saturating_add(1);
			held.good = 0;
		}
	}

	pub(super) fn throttled(&self) {
		let mut held = lock(&self.inner);

		held.good = 0;
		held.streak = held.streak.saturating_add(1);

		if held.streak >= 2 {
			held.streak = 0;
			held.lower();
		}
	}

	pub(super) const fn with(cap: usize) -> Self {
		Self {
			free: Condvar::new(),
			inner: Mutex::new(Inner {
				cap,
				good: 0,
				running: 0,
				streak: 0,
			}),
		}
	}
}

#[derive(Debug)]
pub(super) struct Slot<'slot> {
	limit: &'slot Limit,
}

impl Drop for Slot<'_> {
	fn drop(&mut self) {
		self.limit.release();
	}
}

fn lock(inner: &Mutex<Inner>) -> MutexGuard<'_, Inner> {
	inner.lock().unwrap_or_else(PoisonError::into_inner)
}

pub(super) fn shared() -> &'static Limit {
	static SHARED: LazyLock<Limit> = LazyLock::new(|| Limit::with(CAP));

	&SHARED
}

#[cfg(test)]
pub(super) fn cap_of(limit: &Limit) -> usize {
	lock(&limit.inner).cap
}

#[cfg(test)]
pub(super) fn running_of(limit: &Limit) -> usize {
	lock(&limit.inner).running
}
