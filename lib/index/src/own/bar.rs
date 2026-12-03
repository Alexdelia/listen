use crate::{
	board::{Board, Running},
	dump,
};

use super::stage::Stage;

pub(super) struct Started {
	downloading: Running,
	reading: Running,
	unpacking: Running,
	verifying: Running,
}

impl Started {
	pub(super) const fn bar(&self) -> dump::Bar<'_> {
		dump::Bar {
			downloading: &self.downloading,
			folding: &self.reading,
			unpacking: &self.unpacking,
			verifying: &self.verifying,
		}
	}

	pub(super) fn of(planned: &Board<'_, Stage>) -> miette::Result<Self> {
		Ok(Self {
			downloading: planned.start(Stage::Download)?,
			verifying: planned.start(Stage::Verify)?,
			unpacking: planned.start(Stage::Unpack)?,
			reading: planned.start(Stage::Listen)?,
		})
	}
}
