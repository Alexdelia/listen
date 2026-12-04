mod absorb;
#[cfg(test)]
mod absorb_test;
mod audience;
#[cfg(test)]
mod audience_test;
mod detect;
#[cfg(test)]
mod detect_test;
mod louvain;
#[cfg(test)]
mod louvain_test;
mod similarity;
#[cfg(test)]
mod similarity_test;
#[cfg(test)]
mod test_support;

pub(super) use detect::detect;
pub(super) use similarity::{Similarity, similarity};
