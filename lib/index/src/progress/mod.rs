mod bar;
#[cfg(test)]
mod bar_test;
mod child;
#[cfg(test)]
mod child_test;
mod eta;
#[cfg(test)]
mod eta_test;
mod screen;

use indicatif::HumanBytes;

use super::decide::Decide;

#[cfg(test)]
pub(super) use bar::WIDTH;
pub(super) use bar::{Measure, started, waiting_bar};
pub(super) use child::{complaint, rsync};
pub(super) use screen::{ended, say};

pub(super) fn bytes(size: u64) -> String {
	HumanBytes(size).to_string()
}

pub(super) fn confirm(decide: &dyn Decide, question: &str, default: bool) -> miette::Result<bool> {
	screen::suspended(|| decide.confirm(question, default))
}
