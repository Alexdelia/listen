use std::ops::ControlFlow;

use super::{
	skip::Skip,
	stream::{Shown, Stream},
};

pub(super) fn interact(
	stream: &mut Stream,
	skip: &mut Skip,
	consider: &mut dyn FnMut(Shown) -> miette::Result<ControlFlow<()>>,
) -> miette::Result<()> {
	while let Some(shown) = stream.next(skip)? {
		if consider(shown)?.is_break() {
			return Ok(());
		}
	}

	Ok(())
}
