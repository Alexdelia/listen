use crate::test_support::listen_dump::{OTHER_RECORDING, OWN, listen};

pub(in crate::absorb) const FRESH: usize = 100;
pub(in crate::absorb) const OUTSIDER: u32 = 99;
pub(in crate::absorb) const POOLED: u32 = OWN + 1;

pub(crate) fn day() -> Vec<String> {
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
