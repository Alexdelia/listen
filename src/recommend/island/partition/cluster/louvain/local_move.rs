use std::collections::{BTreeMap, HashMap};

use super::graph::{Graph, Node};

struct Sweep<'graph> {
	community: Vec<usize>,
	graph: &'graph Graph,
	resolution: f64,
	weight: Vec<f64>,
}

impl Sweep<'_> {
	fn gain(&self, degree: f64, target: usize, shared: f64) -> f64 {
		let weight = self.weight.get(target).copied().unwrap_or_default();

		shared - self.resolution * degree * weight / self.graph.total
	}

	fn reachable(&self, node: &Node) -> BTreeMap<usize, f64> {
		let mut reachable = BTreeMap::new();
		let linked = node.adjacent.iter().filter_map(|&(peer, edge)| {
			self.community.get(peer).map(|community| (*community, edge))
		});

		for (community, edge) in linked {
			*reachable.entry(community).or_default() += edge;
		}

		reachable
	}

	fn run(&mut self) -> bool {
		let mut moved = false;

		for (here, node) in self.graph.node.iter().enumerate() {
			let leaving = self.community.get(here).copied().unwrap_or(here);
			self.weigh(leaving, -node.degree);

			let reachable = self.reachable(node);
			let own = reachable.get(&leaving).copied().unwrap_or(0.0_f64);
			let mut best = (leaving, self.gain(node.degree, leaving, own));

			for (target, shared) in reachable {
				let value = self.gain(node.degree, target, shared);
				if value > best.1 {
					best = (target, value);
				}
			}

			self.weigh(best.0, node.degree);
			self.community
				.get_mut(here)
				.into_iter()
				.for_each(|slot| *slot = best.0);
			moved |= best.0 != leaving;
		}

		moved
	}

	fn weigh(&mut self, community: usize, delta: f64) {
		self.weight
			.get_mut(community)
			.into_iter()
			.for_each(|slot| *slot += delta);
	}
}

pub(super) fn local_move(graph: &Graph, resolution: f64) -> (Vec<usize>, usize) {
	let community: Vec<usize> = (0..graph.node.len()).collect();

	if graph.total <= 0.0_f64 {
		return dense(community);
	}

	let mut sweep = Sweep {
		community,
		graph,
		resolution,
		weight: graph.node.iter().map(|node| node.degree).collect(),
	};

	while sweep.run() {}

	dense(sweep.community)
}

fn dense(community: Vec<usize>) -> (Vec<usize>, usize) {
	let mut seen: HashMap<usize, usize> = HashMap::new();

	let relabel = community
		.into_iter()
		.map(|label| {
			let next = seen.len();
			*seen.entry(label).or_insert(next)
		})
		.collect();

	(relabel, seen.len())
}
