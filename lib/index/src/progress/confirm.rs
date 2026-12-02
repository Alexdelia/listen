use crate::decide::Decide;

use super::screen;

pub(crate) fn confirm(decide: &dyn Decide, question: &str, default: bool) -> miette::Result<bool> {
	screen::suspended(|| decide.confirm(question, default))
}
