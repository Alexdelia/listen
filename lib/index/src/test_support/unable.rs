use miette::miette;

use crate::decide::Decide;

pub(crate) struct Unable;

impl Decide for Unable {
	fn confirm(&self, _question: &str, _default: bool) -> miette::Result<bool> {
		Err(miette!("no terminal to ask on"))
	}
}
