use std::{cmp::Reverse, collections::HashMap};

use super::Similarity;

pub(super) fn small(label: &mut [usize], similarity: &Similarity, min_member: usize) {
	while let Some((smallest, largest)) = next_pair(label, min_member) {
		let member: Vec<usize> = label
			.iter()
			.enumerate()
			.filter(|&(_, community)| *community == smallest)
			.map(|(node, _)| node)
			.collect();

		for node in member {
			let host = nearest(node, label, similarity, smallest).unwrap_or(largest);

			label
				.get_mut(node)
				.into_iter()
				.for_each(|slot| *slot = host);
		}
	}
}

fn next_pair(label: &[usize], min_member: usize) -> Option<(usize, usize)> {
	let census = size(label);

	let smallest = census
		.iter()
		.filter(|&(_, count)| *count < min_member)
		.min_by_key(|&(community, count)| (*count, *community))
		.map(|(community, _)| *community)?;

	let largest = census
		.iter()
		.filter(|&(community, _)| *community != smallest)
		.max_by_key(|&(community, count)| (*count, Reverse(*community)))
		.map(|(community, _)| *community)?;

	Some((smallest, largest))
}

fn size(label: &[usize]) -> HashMap<usize, usize> {
	let mut size: HashMap<usize, usize> = HashMap::new();

	for community in label {
		let count = size.entry(*community).or_default();
		*count = count.saturating_add(1);
	}

	size
}

fn nearest(
	node: usize,
	label: &[usize],
	similarity: &Similarity,
	smallest: usize,
) -> Option<usize> {
	let mut best: Option<(usize, f64)> = None;

	for (peer, community) in label.iter().enumerate() {
		if *community == smallest {
			continue;
		}

		let weight = similarity.of(node, peer);
		if weight > 0.0_f64 && best.is_none_or(|(_, top)| weight > top) {
			best = Some((*community, weight));
		}
	}

	best.map(|(community, _)| community)
}
