use std::cmp::Ordering;

use super::stamp;

pub(crate) fn reach(timestamp: &str) -> miette::Result<u64> {
	stamp::reach(timestamp)
}

pub(crate) fn compare(timestamp: &str, against: &str) -> Option<Ordering> {
	Some(reach(timestamp).ok()?.cmp(&reach(against).ok()?))
}
