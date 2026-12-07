use std::cmp::Ordering;

use super::super::dump;

pub(super) fn lost(reached: &str, start: &str) -> bool {
	dump::compare(start, reached).is_some_and(Ordering::is_gt)
}

pub(super) fn behind(reached: &str, start: &str) -> bool {
	dump::compare(start, reached).is_some_and(Ordering::is_lt)
}
