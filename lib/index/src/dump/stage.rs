use super::super::{
	board::{ONCE, Planned},
	progress::Measure,
};

pub(super) const LISTEN: [Stage; 3] = [Stage::Download, Stage::Verify, Stage::Unpack];

pub(super) const MUSIC_BRAINZ: [Stage; 4] = [
	Stage::Download,
	Stage::Verify,
	Stage::Unpack,
	Stage::Relation,
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Stage {
	Download,
	Relation,
	Unpack,
	Verify,
}

impl Planned for Stage {
	type Cost = u64;

	fn measure(self, cost: &u64) -> Measure {
		match self {
			Self::Download | Self::Unpack => Measure::Byte(*cost),
			Self::Verify | Self::Relation => Measure::Step(ONCE),
		}
	}

	fn title(self) -> &'static str {
		match self {
			Self::Download => "download",
			Self::Verify => "verify",
			Self::Unpack => "unpack",
			Self::Relation => "relation",
		}
	}
}
