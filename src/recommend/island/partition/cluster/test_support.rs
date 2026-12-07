use std::collections::HashMap;

use crate::declaration::Source;

use super::super::super::seed::{Listener, Seed};

pub(in crate::recommend::island::partition) fn seeded(listener: &[&[u32]]) -> Vec<Seed> {
	listener
		.iter()
		.enumerate()
		.map(|(index, audience)| Seed {
			mbid: Source::from_bytes([u8::try_from(index).unwrap_or_default(); 16]),
			quality: 2,
			listener: audience
				.iter()
				.map(|user| Listener {
					user: *user,
					weight: 1.0,
				})
				.collect(),
		})
		.collect()
}

pub(super) fn edge(pair: &[(usize, usize)]) -> Vec<(usize, usize, f64)> {
	pair.iter().map(|&(from, to)| (from, to, 1.0_f64)).collect()
}

pub(in crate::recommend::island::partition) fn group(label: &[usize]) -> Vec<Vec<usize>> {
	let mut by: HashMap<usize, Vec<usize>> = HashMap::new();
	for (node, community) in label.iter().enumerate() {
		by.entry(*community).or_default().push(node);
	}

	let mut group: Vec<Vec<usize>> = by.into_values().collect();
	group.sort();
	group
}
