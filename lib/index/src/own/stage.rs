use super::super::{
	board::{Chain, Planned},
	progress::Measure,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Stage {
	Download,
	Verify,
	Unpack,
	Listen,
}

pub(super) const PLAN: [Stage; 4] = [Stage::Download, Stage::Verify, Stage::Unpack, Stage::Listen];

impl Planned for Stage {
	type Cost = Chain;

	fn title(self) -> &'static str {
		match self {
			Self::Download => "download",
			Self::Verify => "verify",
			Self::Unpack => "unpack",
			Self::Listen => "listen",
		}
	}

	fn measure(self, chain: &Chain) -> Measure {
		match self {
			Self::Download | Self::Unpack => Measure::Byte(chain.byte),
			Self::Verify | Self::Listen => Measure::Step(chain.dump),
		}
	}
}
