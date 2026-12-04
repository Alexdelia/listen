use async_std::task::block_on;
use listen_clock::Clock;
use miette::{IntoDiagnostic as _, WrapErr as _};
use musicbrainz_rs::api_bindium::governor::DefaultDirectRateLimiter;
use ureq::{
	Body,
	http::{Response, StatusCode},
};

use super::{
	gave_up::{GaveUp, gave_up_on},
	retry_after::{asked, said},
	wait::{Taken, held, too_long},
};

type Attempt<'attempt> = &'attempt dyn Fn() -> Result<Response<Body>, ureq::Error>;

#[derive(Clone, Copy)]
pub(super) enum Resend {
	Never,
	Safe,
}

#[derive(Debug)]
pub(crate) struct Sent {
	pub body: String,
	pub status: StatusCode,
}

pub(crate) fn send(
	clock: &dyn Clock,
	limiter: &DefaultDirectRateLimiter,
	url: &str,
	attempt: Attempt<'_>,
	failure: &str,
) -> miette::Result<Sent> {
	sent(clock, limiter, url, attempt, failure, Resend::Safe)
}

pub(crate) fn send_once(
	clock: &dyn Clock,
	limiter: &DefaultDirectRateLimiter,
	url: &str,
	attempt: Attempt<'_>,
	failure: &str,
) -> miette::Result<Sent> {
	sent(clock, limiter, url, attempt, failure, Resend::Never)
}

pub(super) fn sent(
	clock: &dyn Clock,
	limiter: &DefaultDirectRateLimiter,
	url: &str,
	attempt: Attempt<'_>,
	failure: &str,
	resend: Resend,
) -> miette::Result<Sent> {
	let mut taken = Taken::none();

	loop {
		block_on(limiter.until_ready());

		let mut response = attempt().into_diagnostic().wrap_err(failure.to_owned())?;
		let status = response.status();

		if throttled(status) {
			let named = said(response.headers()).and_then(|header| asked(header, clock));
			let wait = taken.wait(named);

			listen_agent::hold(clock, url, held(wait));

			if let Some(longer) = named.filter(|asked| too_long(*asked)) {
				return Err(gave_up_on(failure, GaveUp::AskedForLonger(longer)));
			}

			if matches!(resend, Resend::Never) {
				return Err(gave_up_on(failure, GaveUp::NotSentAgain(status)));
			}

			if taken.left() {
				taken.took();
				clock.sleep(wait);
				continue;
			}

			return Err(gave_up_on(failure, GaveUp::StillThrottled(status)));
		}

		return Ok(Sent {
			body: response
				.body_mut()
				.read_to_string()
				.into_diagnostic()
				.wrap_err(failure.to_owned())?,
			status,
		});
	}
}

pub(super) fn throttled(status: StatusCode) -> bool {
	status == StatusCode::TOO_MANY_REQUESTS || status == StatusCode::SERVICE_UNAVAILABLE
}
