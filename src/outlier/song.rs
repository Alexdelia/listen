mod artist;
mod comparable;
#[cfg(test)]
mod comparable_test;
mod similarity;
mod title;
mod word;

pub(super) use comparable::Song;
use similarity::Match;
