use crate::{
	declaration::Source,
	recommend::forecast::{diversify::Pick, profile::Profile},
};

pub(in crate::recommend::forecast) fn pick(byte: u8, expected: f32, seed: u32) -> Pick {
	Pick {
		expected,
		mbid: Source::from_bytes([byte; 16]),
		near: Vec::new(),
		profile: Profile::of_strength([(seed, 1.0)]),
		raw: expected,
		support: 5,
	}
}
