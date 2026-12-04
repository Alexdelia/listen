use std::ops::Range;

pub(in crate::recommend::forecast) const LOVED: u16 = 50;
pub(in crate::recommend::forecast) const ONCE: u16 = 1;

pub(in crate::recommend::forecast) fn fans(
	user_range: Range<u32>,
	recording: u32,
	plays: u16,
) -> Vec<(u32, u32, u16)> {
	user_range.map(|user| (user, recording, plays)).collect()
}
