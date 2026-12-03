use std::{
	collections::HashMap,
	sync::{LazyLock, Mutex, MutexGuard, PoisonError},
	time::{Duration, Instant},
};

use listen_clock::Clock;
use ureq::http::Uri;

static HELD: LazyLock<Mutex<Held>> = LazyLock::new(|| Mutex::new(Held::new()));

type Held = HashMap<Box<str>, Instant>;

fn held() -> MutexGuard<'static, Held> {
	HELD.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn hold(clock: &dyn Clock, url: &str, wait: Duration) {
	let Some(host) = host(url) else {
		return;
	};

	let Some(until) = clock.now().checked_add(wait) else {
		return;
	};

	let mut held = held();
	let latest = held
		.get(host.as_str())
		.map_or(until, |standing| until.max(*standing));

	held.extend([(host.into_boxed_str(), latest)]);
}

pub(super) fn left(clock: &dyn Clock, host: &str) -> Option<Duration> {
	held()
		.get(host)?
		.checked_duration_since(clock.now())
		.filter(|left| !left.is_zero())
}

pub(super) fn host(url: &str) -> Option<String> {
	let uri = url.parse::<Uri>().ok()?;

	Some(uri.host()?.to_owned())
}
