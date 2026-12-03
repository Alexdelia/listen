use std::iter;

use crate::Seed;

pub(in crate::absorb) const DECLARED: usize = 10;
pub(super) const SHARED: usize = 6;
pub(in crate::absorb) const OWN: u32 = 1;
pub(in crate::absorb) const POOL_USER: u32 = 5;
pub(in crate::absorb) const OTHER_RECORDING: usize = 25;
pub(in crate::absorb) const FRESH: usize = 100;
pub(in crate::absorb) const OUTSIDER: u32 = 99;
pub(in crate::absorb) const POOLED: u32 = OWN + 1;

pub(in crate::absorb) fn mbid(recording: usize) -> String {
	format!("00000000-0000-0000-0000-{recording:012x}")
}

pub(in crate::absorb) fn artist(recording: usize) -> String {
	format!("11111111-0000-0000-0000-{recording:012x}")
}

pub(super) fn declaration() -> Vec<Seed> {
	(0..DECLARED)
		.map(|recording| Seed {
			mbid: mbid(recording).parse().unwrap(),
			quality: u8::try_from(recording % 5).unwrap(),
		})
		.collect()
}

pub(in crate::absorb) fn listen(user: u32, recording: usize, plays: usize) -> String {
	iter::repeat_n(
		format!(
			"({user}, '{mbid}', ['{artist}'])",
			mbid = mbid(recording),
			artist = artist(recording)
		),
		plays,
	)
	.collect::<Vec<_>>()
	.join(",")
}

pub(in crate::absorb) fn day() -> Vec<String> {
	vec![
		listen(POOLED, 0, 2),
		listen(POOLED, FRESH, 3),
		listen(POOLED + 1, FRESH, 3),
		listen(OWN, 0, 4),
		(0..OTHER_RECORDING)
			.map(|recording| listen(OUTSIDER, recording, 3))
			.collect::<Vec<_>>()
			.join(","),
	]
}

pub(in crate::absorb) fn morrow() -> Vec<String> {
	vec![
		listen(POOLED, FRESH + 1, 3),
		listen(POOLED + 1, FRESH + 1, 3),
	]
}
