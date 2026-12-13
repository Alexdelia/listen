use std::{ops::Range, time::Duration};

use listen_clock::Clock;
use miette::{Report, miette};
use ureq::Agent;

use super::limit::Limit;

const ATTEMPT_MAX: usize = 8;
const BACKOFF_MAX: Duration = Duration::from_secs(60);

const BACKOFF: [Duration; 6] = [
	Duration::from_secs(1),
	Duration::from_secs(2),
	Duration::from_secs(4),
	Duration::from_secs(8),
	Duration::from_secs(16),
	Duration::from_secs(30),
];

enum Failure {
	Again,
	Fatal(Report),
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
) -> miette::Result<Vec<u8>> {
	let mut attempt = 0;

	loop {
		let reached = {
			let _slot = wire.limit.acquire();

			asked(wire, url, span)
		};

		match reached {
			Ok(body) => {
				wire.limit.settled();

				return Ok(body);
			}
			Err(Failure::Fatal(report)) => return Err(report),
			Err(Failure::Again) => {}
		}

		if attempt >= ATTEMPT_MAX {
			return Err(gave_up(url));
		}

		clock.sleep(backoff(attempt).saturating_add(jitter(span)));
		attempt = attempt.saturating_add(1);
	}
}

fn asked(wire: &Wire<'_>, url: &str, span: &Range<u64>) -> Result<Vec<u8>, Failure> {
	let mut response = wire
		.agent
		.get(url)
		.header(
			"Range",
			format!("bytes={}-{}", span.start, span.end.saturating_sub(1)),
		)
		.call()
		.map_err(|_ignored| Failure::Again)?;

	match response.status().as_u16() {
		200 => Err(Failure::Fatal(range_less(url))),
		206 => {
			let published = response
				.headers()
				.get("content-range")
				.and_then(|value| value.to_str().ok())
				.and_then(total);

			if published != Some(wire.size) {
				return Err(Failure::Fatal(changed(url, wire.size, published)));
			}

			let body = response
				.body_mut()
				.read_to_vec()
				.map_err(|_ignored| Failure::Again)?;

			if held(&body) == span.end.saturating_sub(span.start) {
				Ok(body)
			} else {
				Err(Failure::Again)
			}
		}
		403 | 404 => Err(Failure::Fatal(refused(url, response.status().as_u16()))),
		429 | 503 => {
			wire.limit.throttled();

			Err(Failure::Again)
		}
		_ => Err(Failure::Again),
	}
}

fn backoff(attempt: usize) -> Duration {
	BACKOFF.get(attempt).copied().unwrap_or(BACKOFF_MAX)
}

fn changed(url: &str, expected: u64, published: Option<u64>) -> Report {
	miette!(
		help = "delete the archive and the parts beside it, then run again",
		"{url} no longer holds {expected} bytes, the answer says {}",
		published.map_or_else(|| "nothing".to_owned(), |total| total.to_string())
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

const fn jitter(span: &Range<u64>) -> Duration {
	Duration::from_secs(span.start.rem_euclid(3))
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

fn total(header: &str) -> Option<u64> {
	header.rsplit_once('/')?.1.trim().parse().ok()
}
