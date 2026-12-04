use std::{error::Error, fmt, time::Duration};

use miette::Diagnostic;
use ureq::http::StatusCode;

use super::wait::RETRY;

#[derive(Debug)]
pub(super) enum GaveUp {
	AskedForLonger(Duration),
	NotSentAgain(StatusCode),
	StillThrottled(StatusCode),
}

impl GaveUp {
	pub(super) fn hint(&self) -> String {
		match *self {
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
		match *self {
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
	fn help<'help>(&'help self) -> Option<Box<dyn fmt::Display + 'help>> {
		Some(Box::new(self.hint()))
	}
}

pub(crate) fn gave_up(error: &miette::Report) -> bool {
	error.chain().any(<dyn Error>::is::<GaveUp>)
}

pub(super) fn gave_up_on(failure: &str, reason: GaveUp) -> miette::Report {
	miette::Report::new(reason).wrap_err(failure.to_owned())
}
