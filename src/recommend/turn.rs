pub(super) fn living(from: usize, count: usize, alive: impl Fn(usize) -> bool) -> Option<usize> {
	(0..count)
		.filter_map(|step| from.saturating_add(step).checked_rem(count))
		.find(|turn| alive(*turn))
}
