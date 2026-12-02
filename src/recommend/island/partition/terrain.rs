use std::collections::HashSet;

use super::{super::seed::Library, cluster, island::Island, library_genre::read_genre, name};

const THRESHOLD: f64 = 0.15;
const MIN_MEMBER: usize = 10;

pub(in crate::recommend::island) struct Terrain {
	genre: Vec<Vec<String>>,
	similarity: cluster::Similarity,
}

pub(in crate::recommend::island) fn terrain(library: &Library) -> Terrain {
	Terrain {
		genre: read_genre(library),
		similarity: cluster::similarity(&library.seed, library.user.len()),
	}
}

pub(in crate::recommend::island) fn of(
	terrain: &Terrain,
	granularity: f64,
	without: &HashSet<usize>,
) -> Vec<Island> {
	let kept: Vec<usize> = (0..terrain.genre.len())
		.filter(|seed| !without.contains(seed))
		.collect();

	let label = cluster::detect(
		&terrain.similarity.restrict(&kept),
		THRESHOLD,
		granularity,
		MIN_MEMBER,
	);

	let detected = label.iter().copied().max().map_or(0, |label| label + 1);

	let mut member: Vec<Vec<usize>> = vec![Vec::new(); detected];
	for (node, label) in label.iter().enumerate() {
		if let Some(seed) = kept.get(node) {
			member[*label].push(*seed);
		}
	}
	member.retain(|member| !member.is_empty());

	name::name(&terrain.genre, &member)
		.into_iter()
		.zip(member)
		.map(|(name, member)| Island { name, member })
		.collect()
}
