use crate::declaration::Source;

pub(in crate::recommend::island) const SEED: u32 = 0;
pub(in crate::recommend::island) const LOVED: u32 = 1;
pub(in crate::recommend::island) const BRUSHED: u32 = 2;
pub(in crate::recommend::island) const OTHER: u32 = 3;

pub(in crate::recommend::island) fn mbid(recording: u32) -> String {
	format!("00000000-0000-0000-0000-0000000000{recording:02x}")
}

pub(in crate::recommend::island) fn artist(recording: u32) -> String {
	format!("11111111-0000-0000-0000-0000000000{recording:02x}")
}

pub(in crate::recommend::island) fn source(recording: u32) -> Source {
	mbid(recording).parse().expect("the recording id is a uuid")
}
