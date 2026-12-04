use super::{graph::Graph, local_move::local_move};

pub(in crate::recommend::island::partition::cluster) fn of(
	node: usize,
	edge: &[(usize, usize, f64)],
	resolution: f64,
) -> Vec<usize> {
	let mut graph = Graph::of(node, edge);
	let mut label: Vec<usize> = (0..node).collect();

	loop {
		let (community, count) = local_move(&graph, resolution);

		if count == graph.node.len() {
			return label;
		}

		for entry in &mut label {
			*entry = community.get(*entry).copied().unwrap_or(*entry);
		}

		graph = graph.shrink(&community, count);
	}
}
