use std::{io::Write, path::Path};

use chrono::NaiveDate;
use serde::Serialize;

use super::{forecast, island, listen_count, recommendation::Recommendation, skip::Skip};

pub(super) trait Feed {
	fn next(&mut self, skip: &Skip) -> miette::Result<Option<Recommendation>>;
}

pub(super) struct Fed {
	pub feed: Box<dyn Feed>,
	pub report: Report,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Report {
	CollaborativeFiltering {
		username: String,
	},
	Forecast(forecast::Report),
	Island(island::Report),
	ListenCount(listen_count::Report),
	WeeklyExploration {
		username: String,
		week: Vec<NaiveDate>,
	},
}

impl Report {
	pub(super) fn labelled(self, recording: &Path) -> Self {
		match self {
			Self::CollaborativeFiltering { username } => Self::CollaborativeFiltering { username },
			Self::Forecast(report) => Self::Forecast(report.labelled(recording)),
			Self::Island(report) => Self::Island(report.labelled(recording)),
			Self::ListenCount(report) => Self::ListenCount(report),
			Self::WeeklyExploration { username, week } => {
				Self::WeeklyExploration { username, week }
			}
		}
	}

	pub(super) fn print(self, out: &mut dyn Write) -> miette::Result<()> {
		match self {
			Self::CollaborativeFiltering {
				username: _username,
			} => Ok(()),
			Self::Forecast(report) => report.print(out),
			Self::Island(report) => report.print(out),
			Self::ListenCount(report) => report.print(out),
			Self::WeeklyExploration {
				username: _username,
				week: _week,
			} => Ok(()),
		}
	}
}
