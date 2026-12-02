use std::{
	error::Error,
	fmt,
	num::NonZeroU32,
	sync::{Arc, LazyLock},
	thread,
	time::Duration,
};

use async_std::task::block_on;
use chrono::{NaiveDateTime, Utc};
use miette::{Diagnostic, IntoDiagnostic, WrapErr};
use musicbrainz_rs::api_bindium::governor::{DefaultDirectRateLimiter, Quota, RateLimiter};
use ureq::{
	Body,
	http::{HeaderMap, Response, StatusCode},
};

#[allow(clippy::unwrap_used, reason = "1 is valid NonZeroU32")]
const PER_SECOND: NonZeroU32 = NonZeroU32::new(1).unwrap();

pub(super) const RETRY: u8 = 4;

pub(super) const UNSAID_WAIT: Duration = Duration::from_secs(2);
pub(super) const LONGEST_WAIT: Duration = Duration::from_secs(60);
pub(super) const MARGIN: Duration = Duration::from_secs(1);

pub(super) const FIXDATE: &str = "%a, %d %b %Y %H:%M:%S GMT";
pub(super) const RFC_850: &str = "%A, %d-%b-%y %H:%M:%S GMT";
pub(super) const ASCTIME: &str = "%a %b %e %H:%M:%S %Y";

pub(super) const RETRY_AFTER: &str = "retry-after";
pub(super) const RESET_IN: &str = "x-ratelimit-reset-in";

static LIMITER: LazyLock<Arc<DefaultDirectRateLimiter>> =
	LazyLock::new(|| Arc::new(RateLimiter::direct(Quota::per_second(PER_SECOND))));

pub(crate) fn limiter() -> Arc<DefaultDirectRateLimiter> {
	LIMITER.clone()
}

pub(crate) fn block_ready() {
	block_on(LIMITER.until_ready());
}

pub(crate) struct Sent {
	pub status: StatusCode,
	pub body: String,
}

#[derive(Clone, Copy)]
pub(super) enum Resend {
	Safe,
	Never,
}

pub(crate) fn send(
	url: &str,
	attempt: impl Fn() -> Result<Response<Body>, ureq::Error>,
	failure: &str,
) -> miette::Result<Sent> {
	sent(url, attempt, failure, Resend::Safe)
}

pub(crate) fn send_once(
	url: &str,
	attempt: impl Fn() -> Result<Response<Body>, ureq::Error>,
	failure: &str,
) -> miette::Result<Sent> {
	sent(url, attempt, failure, Resend::Never)
}

pub(super) fn sent(
	url: &str,
	attempt: impl Fn() -> Result<Response<Body>, ureq::Error>,
	failure: &str,
	resend: Resend,
) -> miette::Result<Sent> {
	let mut taken = Taken::none();

	loop {
		block_ready();

		let mut response = attempt().into_diagnostic().wrap_err(failure.to_owned())?;
		let status = response.status();

		if throttled(status) {
			let named = said(response.headers()).and_then(asked);
			let wait = taken.wait(named);

			listen_agent::hold(url, held(wait));

			if let Some(named) = named.filter(|named| too_long(*named)) {
				return Err(gave_up_on(failure, GaveUp::AskedForLonger(named)));
			}

			if matches!(resend, Resend::Never) {
				return Err(gave_up_on(failure, GaveUp::NotSentAgain(status)));
			}

			if taken.left() {
				taken.took();
				thread::sleep(wait);
				continue;
			}

			return Err(gave_up_on(failure, GaveUp::StillThrottled(status)));
		}

		return Ok(Sent {
			status,
			body: response
				.body_mut()
				.read_to_string()
				.into_diagnostic()
				.wrap_err(failure.to_owned())?,
		});
	}
}

pub(super) struct Taken {
	waits: u8,
}

impl Taken {
	pub(super) const fn none() -> Self {
		Self { waits: 0 }
	}

	pub(super) fn wait(&self, named: Option<Duration>) -> Duration {
		let ladder = unsaid(self.waits);

		named.map_or(ladder, |named| sit_through(named).max(ladder))
	}

	pub(super) const fn left(&self) -> bool {
		self.waits < RETRY
	}

	pub(super) const fn took(&mut self) {
		self.waits += 1;
	}
}

pub(super) fn throttled(status: StatusCode) -> bool {
	status == StatusCode::TOO_MANY_REQUESTS || status == StatusCode::SERVICE_UNAVAILABLE
}

pub(super) fn said(headers: &HeaderMap) -> Option<&str> {
	headers
		.get(RETRY_AFTER)
		.or_else(|| headers.get(RESET_IN))?
		.to_str()
		.ok()
}

pub(super) const fn sit_through(asked: Duration) -> Duration {
	asked.saturating_add(MARGIN)
}

pub(super) fn unsaid(taken: u8) -> Duration {
	UNSAID_WAIT.saturating_mul(2u32.saturating_pow(u32::from(taken)))
}

pub(super) fn too_long(wait: Duration) -> bool {
	wait > LONGEST_WAIT
}

#[derive(Debug)]
pub(super) enum GaveUp {
	AskedForLonger(Duration),
	NotSentAgain(StatusCode),
	StillThrottled(StatusCode),
}

impl GaveUp {
	pub(super) fn hint(&self) -> String {
		match self {
			Self::AskedForLonger(wait) => format!(
				"the service is asking to be left alone, run it again in {seconds}s",
				seconds = wait.as_secs()
			),
			Self::NotSentAgain(_) => String::from(
				"the service took the request or refused it, running it again is the only way to tell",
			),
			Self::StillThrottled(_) => {
				String::from("the service is still refusing, run it again later")
			}
		}
	}
}

impl fmt::Display for GaveUp {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Self::AskedForLonger(wait) => write!(
				f,
				"throttled for {seconds}s, longer than this run waits out",
				seconds = wait.as_secs()
			),
			Self::NotSentAgain(status) => write!(
				f,
				"throttled ({status}), and this request is not one to send twice"
			),
			Self::StillThrottled(status) => write!(
				f,
				"throttled ({status}) through every one of the {RETRY} retries"
			),
		}
	}
}

impl Error for GaveUp {}

impl Diagnostic for GaveUp {
	fn help<'a>(&'a self) -> Option<Box<dyn fmt::Display + 'a>> {
		Some(Box::new(self.hint()))
	}
}

pub(super) fn gave_up_on(failure: &str, reason: GaveUp) -> miette::Report {
	miette::Report::new(reason).wrap_err(failure.to_owned())
}

pub(crate) fn gave_up(e: &miette::Report) -> bool {
	e.chain().any(<dyn Error>::is::<GaveUp>)
}

pub(super) fn held(wait: Duration) -> Duration {
	wait.min(sit_through(LONGEST_WAIT))
}

pub(super) fn asked(said: &str) -> Option<Duration> {
	let said = said.trim();

	seconds(said)
		.or_else(|| date(said))
		.filter(|wait| !wait.is_zero())
}

pub(super) fn seconds(said: &str) -> Option<Duration> {
	Some(Duration::from_secs(said.parse().ok()?))
}

pub(super) fn date(said: &str) -> Option<Duration> {
	let at = [FIXDATE, RFC_850, ASCTIME]
		.into_iter()
		.find_map(|format| NaiveDateTime::parse_from_str(said, format).ok())?;

	at.and_utc().signed_duration_since(Utc::now()).to_std().ok()
}
