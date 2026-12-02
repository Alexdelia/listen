use std::{
	collections::HashMap,
	sync::{LazyLock, Mutex, MutexGuard, PoisonError},
	thread,
	time::{Duration, Instant},
};

use ureq::{
	Body, Error, SendBody,
	http::{Request, Response, Uri},
	middleware::MiddlewareNext,
};

type Held = HashMap<Box<str>, Instant>;

static HELD: LazyLock<Mutex<Held>> = LazyLock::new(|| Mutex::new(Held::new()));

fn held() -> MutexGuard<'static, Held> {
	HELD.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn hold(url: &str, wait: Duration) {
	let Some(host) = host(url) else {
		return;
	};

	let Some(until) = Instant::now().checked_add(wait) else {
		return;
	};

	let mut held = held();

	if held
		.get(host.as_str())
		.is_none_or(|standing| *standing < until)
	{
		held.insert(host.into_boxed_str(), until);
	}
}

pub(crate) fn gate(
	request: Request<SendBody>,
	next: MiddlewareNext,
) -> Result<Response<Body>, Error> {
	if let Some(host) = request.uri().host() {
		wait_out(host);
	}

	next.handle(request)
}

fn wait_out(host: &str) {
	while let Some(left) = left(host) {
		thread::sleep(left);
	}
}

pub(super) fn left(host: &str) -> Option<Duration> {
	held().get(host)?.checked_duration_since(Instant::now())
}

pub(super) fn host(url: &str) -> Option<String> {
	let uri = url.parse::<Uri>().ok()?;

	Some(uri.host()?.to_owned())
}
