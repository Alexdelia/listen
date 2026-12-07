use std::time::{Duration, Instant, SystemTime};

pub trait Clock: Send + Sync {
	fn now(&self) -> Instant;
	fn sleep(&self, wait: Duration);
	fn system(&self) -> SystemTime;
}
