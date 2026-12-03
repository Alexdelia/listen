use std::path::Path;

use super::{super::space, pending::Pending};

pub(crate) fn room(root: &Path, pending: &[&Pending], at_once: u64) -> miette::Result<()> {
	let biggest = pending
		.iter()
		.map(|waiting| waiting.size)
		.max()
		.unwrap_or_default();

	space::require(root, biggest.saturating_mul(at_once))
}

pub(crate) fn weight(pending: &[&Pending]) -> u64 {
	pending.iter().map(|waiting| waiting.size).sum()
}
