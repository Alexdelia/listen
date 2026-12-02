use super::super::{
	board::{ONCE, Planned},
	index::layout::BUCKET,
	progress::Measure,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Stage {
	Library,
	Compact,
	Recording,
	Own,
	Pool,
	Artist,
	Credit,
	Stat,
	UserStat,
	Listen,
	Listener,
}

pub(super) const PLAN: [Stage; 11] = [
	Stage::Library,
	Stage::Compact,
	Stage::Recording,
	Stage::Own,
	Stage::Pool,
	Stage::Artist,
	Stage::Credit,
	Stage::Stat,
	Stage::UserStat,
	Stage::Listen,
	Stage::Listener,
];

impl Planned for Stage {
	type Cost = usize;

	fn title(self) -> &'static str {
		match self {
			Self::Library => "library",
			Self::Compact => "compact",
			Self::Recording => "recording",
			Self::Own => "own",
			Self::Pool => "pool",
			Self::Artist => "artist",
			Self::Credit => "credit",
			Self::Stat => "stat",
			Self::UserStat => "user stat",
			Self::Listen => "listen",
			Self::Listener => "listener",
		}
	}

	fn measure(self, batch: &usize) -> Measure {
		Measure::Step(self.total(u64::try_from(*batch).unwrap_or(ONCE)))
	}
}

impl Stage {
	pub(super) fn total(self, batch: u64) -> u64 {
		match self {
			Self::Library | Self::Artist => batch,
			Self::Compact | Self::Stat | Self::Listen => u64::from(BUCKET),
			Self::Recording
			| Self::Own
			| Self::Pool
			| Self::Credit
			| Self::UserStat
			| Self::Listener => ONCE,
		}
	}
}
