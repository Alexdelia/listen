use std::{
	sync::Mutex,
	time::{Duration, Instant},
};

use super::token::Token;

pub(super) const MARGIN: Duration = Duration::from_secs(60);

pub(super) struct Held {
	pub(super) access: String,
	pub(super) until: Instant,
}

static HELD: Mutex<Option<Held>> = Mutex::new(None);

pub(super) fn access() -> Option<String> {
	let held = HELD.lock().ok()?;

	held.as_ref()
		.filter(|held| fresh(held, Instant::now()))
		.map(|held| held.access.clone())
}

pub(super) fn keep(token: &Token) {
	let Some(lasts) = token.lasts else {
		return;
	};

	if let Ok(mut held) = HELD.lock() {
		*held = Some(Held {
			access: token.access.clone(),
			until: Instant::now() + lasts,
		});
	}
}

pub(super) fn fresh(held: &Held, now: Instant) -> bool {
	now + MARGIN < held.until
}
