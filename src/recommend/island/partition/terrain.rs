use std::{
	collections::{BTreeMap, HashSet},
	path::Path,
};

use super::{super::seed::Library, cluster, island::Island, library_genre::read_genre, name};

const THRESHOLD: f64 = 0.15;
const MIN_MEMBER: usize = 10;

pub(in crate::recommend::island) struct Terrain {
	genre: Vec<Vec<String>>,
	similarity: cluster::Similarity,
}

pub(in crate::recommend::island) fn terrain(library: &Library, recording: &Path) -> Terrain {
	Terrain {
		genre: read_genre(library, recording),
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

	let mut group: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
	for (community, seed) in label.into_iter().zip(kept) {
		group.entry(community).or_default().push(seed);
	}
	let member: Vec<Vec<usize>> = group.into_values().collect();

	name::name(&terrain.genre, &member)
		.into_iter()
		.zip(member)
		.map(|(name, found)| Island {
			name,
			member: found,
		})
		.collect()
}
