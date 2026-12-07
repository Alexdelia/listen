use super::super::{super::dump::Pending, work::Reach};

pub(in crate::absorb) const FOLDED: u64 = 1 << 20;
pub(in crate::absorb) const WAITING: u64 = 1 << 21;

pub(in crate::absorb) fn waiting(number: u32, reach: u64, size: u64) -> Pending {
	Pending {
		name: format!("listenbrainz-dump-{number}-{reach}-incremental"),
		archive: format!("listenbrainz-spark-dump-{number}-{reach}-incremental.tar"),
		number,
		size,
		reach,
	}
}

pub(in crate::absorb) fn reaching(covered: &str, through: Option<u32>) -> Reach {
	Reach {
		absorbed: 0,
		covered: covered.to_owned(),
		gap: Vec::new(),
		through,
	}
}
