mod absorb;
#[cfg(test)]
mod absorb_test;
mod louvain;
#[cfg(test)]
mod louvain_test;
mod similarity;
#[cfg(test)]
mod similarity_test;
#[cfg(test)]
pub(super) mod test_support;

pub(super) use similarity::{Similarity, similarity};

pub(super) fn detect(
	similarity: &Similarity,
	threshold: f64,
	resolution: f64,
	min_member: usize,
) -> Vec<usize> {
	let mut label = louvain::of(similarity.seed(), &similarity.edge(threshold), resolution);
	absorb::small(&mut label, similarity, min_member);

	label
}
