use std::time::Duration;

pub(super) const LONGEST_WAIT: Duration = Duration::from_secs(60);
pub(super) const MARGIN: Duration = Duration::from_secs(1);
pub(super) const RETRY: u8 = 4;
pub(super) const UNSAID_WAIT: Duration = Duration::from_secs(2);

pub(super) struct Taken {
	waits: u8,
}

impl Taken {
	pub(super) const fn left(&self) -> bool {
		self.waits < RETRY
	}

	pub(super) const fn none() -> Self {
		Self { waits: 0 }
	}

	pub(super) const fn took(&mut self) {
		self.waits = self.waits.saturating_add(1);
	}

	pub(super) fn wait(&self, named: Option<Duration>) -> Duration {
		let ladder = unsaid(self.waits);

		named.map_or(ladder, |asked| sit_through(asked).max(ladder))
	}
}

pub(super) fn held(wait: Duration) -> Duration {
	wait.min(sit_through(LONGEST_WAIT))
}

pub(super) const fn sit_through(asked: Duration) -> Duration {
	asked.saturating_add(MARGIN)
}

pub(super) fn too_long(wait: Duration) -> bool {
	wait > LONGEST_WAIT
}

pub(super) fn unsaid(taken: u8) -> Duration {
	UNSAID_WAIT.saturating_mul(2_u32.saturating_pow(u32::from(taken)))
}
