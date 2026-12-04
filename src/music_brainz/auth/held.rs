use std::{
	sync::{Mutex, MutexGuard, PoisonError},
	time::{Duration, Instant},
};

use listen_clock::Clock;

use super::token::Token;

pub(super) const MARGIN: Duration = Duration::from_secs(60);

static HELD: Mutex<Option<Held>> = Mutex::new(None);

pub(super) struct Held {
	pub access: String,
	pub until: Instant,
}

pub(super) fn access(clock: &dyn Clock) -> Option<String> {
	held()
		.as_ref()
		.filter(|standing| fresh(standing, clock.now()))
		.map(|standing| standing.access.clone())
}

pub(super) fn fresh(held: &Held, now: Instant) -> bool {
	now.checked_add(MARGIN)
		.is_some_and(|margin| margin < held.until)
}

pub(super) fn keep(clock: &dyn Clock, token: &Token) {
	let Some(until) = token.lasts.and_then(|lasts| clock.now().checked_add(lasts)) else {
		return;
	};

	*held() = Some(Held {
		access: token.access.clone(),
		until,
	});
}

fn held() -> MutexGuard<'static, Option<Held>> {
	HELD.lock().unwrap_or_else(PoisonError::into_inner)
}
