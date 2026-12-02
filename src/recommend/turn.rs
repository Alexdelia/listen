pub(super) fn living(from: usize, count: usize, alive: impl Fn(usize) -> bool) -> Option<usize> {
	(0..count)
		.map(|step| (from + step) % count)
		.find(|turn| alive(*turn))
}
