use std::{ops::Range, time::Duration};

use listen_clock::Clock;
use miette::{Report, miette};
use ureq::Agent;

use super::limit::Limit;

pub(super) const ATTEMPT_MAX: usize = 8;
const BACKOFF_MAX: Duration = Duration::from_secs(60);
const BODY_MAX: u64 = 64 * 1024 * 1024;

const BACKOFF: [Duration; 6] = [
	Duration::from_secs(1),
	Duration::from_secs(2),
	Duration::from_secs(4),
	Duration::from_secs(8),
	Duration::from_secs(16),
	Duration::from_secs(30),
];

enum Trouble {
	Again,
	Changed(Report),
	Fatal(Report),
}

#[derive(Debug)]
pub(super) enum Failure {
	Changed(Report),
	Fatal(Report),
}

impl From<Report> for Failure {
	fn from(report: Report) -> Self {
		Self::Fatal(report)
	}
}

impl From<Failure> for Report {
	fn from(failure: Failure) -> Self {
		match failure {
			Failure::Changed(report) | Failure::Fatal(report) => report,
		}
	}
}

pub(super) struct Wire<'wire> {
	pub agent: &'wire Agent,
	pub limit: &'wire Limit,
	pub size: u64,
}

pub(super) fn pulled(
	wire: &Wire<'_>,
	clock: &dyn Clock,
	url: &str,
	span: &Range<u64>,
) -> Result<Vec<u8>, Failure> {
	for attempt in 0..ATTEMPT_MAX {
		let reached = {
			let _slot = wire.limit.acquire();

			asked(wire, url, span)
		};

		match reached {
			Ok(body) => {
				wire.limit.settled();

				return Ok(body);
			}
			Err(Trouble::Again) => {}
			Err(Trouble::Changed(report)) => return Err(Failure::Changed(report)),
			Err(Trouble::Fatal(report)) => return Err(Failure::Fatal(report)),
		}

		if attempt.saturating_add(1) < ATTEMPT_MAX {
			clock.sleep(backoff(attempt).saturating_add(jitter(span, attempt)));
		}
	}

	Err(Failure::Fatal(gave_up(url)))
}

fn asked(wire: &Wire<'_>, url: &str, span: &Range<u64>) -> Result<Vec<u8>, Trouble> {
	let mut response = wire
		.agent
		.get(url)
		.header(
			"Range",
			format!("bytes={}-{}", span.start, span.end.saturating_sub(1)),
		)
		.call()
		.map_err(|_ignored| Trouble::Again)?;

	match response.status().as_u16() {
		200 => Err(Trouble::Fatal(range_less(url))),
		206 => {
			let answered = response
				.headers()
				.get("content-range")
				.and_then(|value| value.to_str().ok())
				.and_then(range_of);
			let Some((started, published)) = answered else {
				return Err(Trouble::Fatal(unranged(url)));
			};

			if published != wire.size {
				return Err(Trouble::Changed(changed(url, wire.size, published)));
			}

			if started != span.start {
				return Err(Trouble::Fatal(shifted(url, span.start, started)));
			}

			let body = response
				.body_mut()
				.with_config()
				.limit(BODY_MAX)
				.read_to_vec()
				.map_err(|_ignored| Trouble::Again)?;

			if held(&body) == span.end.saturating_sub(span.start) {
				Ok(body)
			} else {
				Err(Trouble::Again)
			}
		}
		408 | 429 | 503 => {
			wire.limit.throttled();

			Err(Trouble::Again)
		}
		400..=499 => Err(Trouble::Fatal(refused(url, response.status().as_u16()))),
		_ => Err(Trouble::Again),
	}
}

fn backoff(attempt: usize) -> Duration {
	BACKOFF.get(attempt).copied().unwrap_or(BACKOFF_MAX)
}

fn changed(url: &str, expected: u64, published: u64) -> Report {
	miette!(
		help = "run it again, the listing is read afresh and the transfer starts over",
		"{url} no longer holds {expected} bytes, the answer says {published}"
	)
}

fn gave_up(url: &str) -> Report {
	miette!(
		help = "run it again, the transfer resumes where it stopped",
		"{url} was asked {ATTEMPT_MAX} times and did not answer in full"
	)
}

fn held(body: &[u8]) -> u64 {
	u64::try_from(body.len()).unwrap_or(0)
}

fn jitter(span: &Range<u64>, attempt: usize) -> Duration {
	let step = u64::try_from(attempt).unwrap_or(0);

	Duration::from_millis(
		span.start
			.wrapping_mul(31)
			.saturating_add(step)
			.rem_euclid(1_000),
	)
}

fn range_less(url: &str) -> Report {
	miette!(
		help = "the transfer cannot resume without byte ranges",
		"{url} answered the whole file to a ranged request"
	)
}

fn refused(url: &str, status: u16) -> Report {
	miette!("{url} answered {status}")
}

fn range_of(header: &str) -> Option<(u64, u64)> {
	let (start, rest) = header.strip_prefix("bytes ")?.split_once('-')?;
	let (_, total) = rest.split_once('/')?;

	Some((start.trim().parse().ok()?, total.trim().parse().ok()?))
}

fn shifted(url: &str, asked: u64, started: u64) -> Report {
	miette!(
		help = "run it again, the transfer asks for the range it is missing",
		"{url} answered a range starting at {started}, the transfer asked for {asked}"
	)
}

fn unranged(url: &str) -> Report {
	miette!(
		help = "a partial answer has to name the range and size it holds",
		"{url} answered 206 without a usable Content-Range"
	)
}
