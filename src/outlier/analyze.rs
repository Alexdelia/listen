mod analysis;
#[cfg(test)]
mod analysis_test;
mod assign;
mod rate;
mod undeclared;

pub(super) use analysis::{Analysis, Record, analyze};
pub(super) use undeclared::Undeclared;
