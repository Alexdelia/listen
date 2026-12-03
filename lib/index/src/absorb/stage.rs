use super::super::{
	board::{Chain, ONCE, Planned},
	index::layout::BUCKET,
	progress::Measure,
};

pub(super) const PLAN: [Stage; 10] = [
	Stage::Download,
	Stage::Verify,
	Stage::Unpack,
	Stage::Fold,
	Stage::Recording,
	Stage::Credit,
	Stage::Listen,
	Stage::Listener,
	Stage::Stat,
	Stage::UserStat,
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Stage {
	Credit,
	Download,
	Fold,
	Listen,
	Listener,
	Recording,
	Stat,
	Unpack,
	UserStat,
	Verify,
}

impl Planned for Stage {
	type Cost = Chain;

	fn measure(self, cost: &Chain) -> Measure {
		match self {
			Self::Download | Self::Unpack => Measure::Byte(cost.byte),
			Self::Verify | Self::Fold => Measure::Step(cost.dump),
			Self::Listen | Self::Stat => Measure::Step(u64::from(BUCKET)),
			Self::Recording | Self::Credit | Self::Listener | Self::UserStat => Measure::Step(ONCE),
		}
	}

	fn title(self) -> &'static str {
		match self {
			Self::Download => "download",
			Self::Verify => "verify",
			Self::Unpack => "unpack",
			Self::Fold => "fold",
			Self::Recording => "recording",
			Self::Credit => "credit",
			Self::Listen => "listen",
			Self::Listener => "listener",
			Self::Stat => "stat",
			Self::UserStat => "user stat",
		}
	}
}
