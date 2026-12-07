pub(in crate::outlier) struct Window {
	pub from: u64,
	pub to: u64,
}

pub(in crate::outlier) struct Covered {
	pub ago: u64,
	pub gap: Vec<Window>,
}

impl Covered {
	pub(in crate::outlier) fn days(&self, age: u64) -> u64 {
		age.saturating_sub(self.ago)
			.saturating_sub(self.missed(age))
	}

	fn missed(&self, age: u64) -> u64 {
		self.gap
			.iter()
			.map(|window| self.overlap(window, age))
			.sum()
	}

	fn overlap(&self, window: &Window, age: u64) -> u64 {
		window.from.min(age).saturating_sub(window.to.max(self.ago))
	}
}

impl Window {
	pub(in crate::outlier) const fn days(&self) -> u64 {
		self.from.saturating_sub(self.to)
	}
}
