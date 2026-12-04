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
	Island(island::Report),
	Forecast(forecast::Report),
	CollaborativeFiltering {
		username: String,
	},
	WeeklyExploration {
		username: String,
		week: Vec<NaiveDate>,
	},
	ListenCount(listen_count::Report),
}

impl Report {
	pub(super) fn print(&self) -> miette::Result<()> {
		match self {
			Self::Island(report) => report.print(&mut listen_terminal::Screen),
			Self::Forecast(report) => report.print(&mut listen_terminal::Screen),
			Self::ListenCount(report) => report.print(&mut listen_terminal::Screen),
			Self::CollaborativeFiltering { .. } | Self::WeeklyExploration { .. } => Ok(()),
		}
	}
}
