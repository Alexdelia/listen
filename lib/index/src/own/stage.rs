use super::super::{
	board::{Chain, Planned},
	progress::Measure,
};

pub(super) const PLAN: [Stage; 4] = [Stage::Download, Stage::Verify, Stage::Unpack, Stage::Listen];

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Stage {
	Download,
	Listen,
	Unpack,
	Verify,
}

impl Planned for Stage {
	type Cost = Chain;

	fn measure(self, cost: &Chain) -> Measure {
		match self {
			Self::Download | Self::Unpack => Measure::Byte(cost.byte),
			Self::Verify | Self::Listen => Measure::Step(cost.dump),
		}
	}

	fn title(self) -> &'static str {
		match self {
			Self::Download => "download",
			Self::Verify => "verify",
			Self::Unpack => "unpack",
			Self::Listen => "listen",
		}
	}
}
