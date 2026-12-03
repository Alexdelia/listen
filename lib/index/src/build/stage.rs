use super::super::{
	board::{ONCE, Planned},
	index::layout::BUCKET,
	progress::Measure,
};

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

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Stage {
	Artist,
	Compact,
	Credit,
	Library,
	Listen,
	Listener,
	Own,
	Pool,
	Recording,
	Stat,
	UserStat,
}

impl Planned for Stage {
	type Cost = usize;

	fn measure(self, cost: &usize) -> Measure {
		Measure::Step(self.total(u64::try_from(*cost).unwrap_or(ONCE)))
	}

	fn title(self) -> &'static str {
		match self {
			Self::Artist => "artist",
			Self::Compact => "compact",
			Self::Credit => "credit",
			Self::Library => "library",
			Self::Listen => "listen",
			Self::Listener => "listener",
			Self::Own => "own",
			Self::Pool => "pool",
			Self::Recording => "recording",
			Self::Stat => "stat",
			Self::UserStat => "user stat",
		}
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
