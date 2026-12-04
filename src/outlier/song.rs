mod artist;
mod comparable;
#[cfg(test)]
mod comparable_test;
mod similarity;
#[cfg(test)]
mod similarity_test;
mod title;
#[cfg(test)]
mod title_test;
mod word;

pub(super) use comparable::Song;
use similarity::Match;
