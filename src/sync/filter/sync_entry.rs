use crate::declaration::Source;

#[derive(Default, Debug)]
pub(in crate::sync) struct SyncEntry {
	pub add: Vec<Source>,
	pub remove: Vec<Source>,
}

impl SyncEntry {
	pub(in crate::sync) const fn changed(&self) -> bool {
		!self.add.is_empty() || !self.remove.is_empty()
	}

	pub(super) fn sort(&mut self) {
		self.add.sort();
		self.remove.sort();
	}
}
