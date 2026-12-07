use console::Term;

use crate::prompt;

pub(crate) struct Terminal(pub Term);

impl listen_index::Decide for Terminal {
	fn confirm(&self, question: &str, default: bool) -> miette::Result<bool> {
		prompt::confirm(&self.0, question, default)
	}
}
