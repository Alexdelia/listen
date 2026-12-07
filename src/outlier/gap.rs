mod cover;
#[cfg(test)]
mod cover_test;
mod read;
#[cfg(test)]
mod read_test;
mod say;
#[cfg(test)]
mod say_test;

pub(super) use cover::Covered;
#[cfg(test)]
pub(super) use cover::Window;
pub(super) use read::{covered, seconds};
