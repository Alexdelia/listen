use listen_index::Decide;

pub(in crate::outlier) struct Accept;

impl Decide for Accept {
	fn confirm(&self, _question: &str, _default: bool) -> miette::Result<bool> {
		Ok(true)
	}
}
