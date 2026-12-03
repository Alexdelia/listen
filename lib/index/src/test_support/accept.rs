use crate::decide::Decide;

pub(crate) struct Accept;

impl Decide for Accept {
	fn confirm(&self, _question: &str, _default: bool) -> miette::Result<bool> {
		Ok(true)
	}
}
