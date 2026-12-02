mod cluster;
#[cfg(test)]
mod cluster_test;
mod genre;
#[cfg(test)]
mod genre_test;
mod name;
#[cfg(test)]
mod name_test;
mod requested;
#[cfg(test)]
mod requested_test;

use std::collections::HashSet;

use crate::declaration::Source;

use super::seed::{Library, Seed, mean_q};

const THRESHOLD: f64 = 0.15;
const MIN_MEMBER: usize = 10;

pub(super) struct Request {
	pub recording: Vec<Source>,
	pub genre: Vec<String>,
}

impl Request {
	pub(super) const fn asked(&self) -> bool {
		!self.recording.is_empty() || !self.genre.is_empty()
	}
}

pub(super) struct Island {
	pub name: String,
	pub member: Vec<usize>,
}

impl Island {
	pub(super) fn q(&self, seed: &[Seed]) -> f32 {
		mean_q(self.member.iter().filter_map(|member| seed.get(*member)))
	}
}

pub(super) struct Terrain {
	genre: Vec<Vec<String>>,
	similarity: cluster::Similarity,
}

pub(super) fn terrain(library: &Library) -> Terrain {
	Terrain {
		genre: read_genre(library),
		similarity: cluster::similarity(&library.seed, library.user.len()),
	}
}

pub(super) fn of(terrain: &Terrain, granularity: f64, without: &HashSet<usize>) -> Vec<Island> {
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

pub(super) fn requested(library: &Library, request: &Request) -> miette::Result<Vec<Island>> {
	let (name, member) = requested::island(library, &read_genre(library), request)?;

	Ok(vec![Island { name, member }])
}

fn read_genre(library: &Library) -> Vec<Vec<String>> {
	library
		.seed
		.iter()
		.map(|seed| genre::read(seed.mbid))
		.collect()
}
