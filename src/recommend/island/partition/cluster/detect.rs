use super::{Similarity, absorb, louvain};

pub(in crate::recommend::island::partition) fn detect(
	similarity: &Similarity,
	threshold: f64,
	resolution: f64,
	min_member: usize,
) -> Vec<usize> {
	let mut label = louvain::of(similarity.seed(), &similarity.edge(threshold), resolution);
	absorb::small(&mut label, similarity, min_member);

	label
}
