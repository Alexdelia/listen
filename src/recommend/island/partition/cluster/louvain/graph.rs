use std::{cmp::Ordering, collections::BTreeMap};

#[derive(Clone, Default)]
pub(super) struct Node {
	pub adjacent: Vec<(usize, f64)>,
	pub degree: f64,
	pub self_loop: f64,
}

pub(super) struct Graph {
	pub node: Vec<Node>,
	pub total: f64,
}

impl Graph {
	pub(super) fn of(count: usize, edge: &[(usize, usize, f64)]) -> Self {
		let mut graph = Self {
			node: vec![Node::default(); count],
			total: 0.0,
		};

		for (from, to, weight) in edge.iter().copied() {
			graph.total = 2.0_f64.mul_add(weight, graph.total);

			if from == to {
				graph
					.node
					.get_mut(from)
					.into_iter()
					.for_each(|node| node.loop_back(weight));
			} else {
				graph
					.node
					.get_mut(from)
					.into_iter()
					.for_each(|node| node.attach(to, weight));
				graph
					.node
					.get_mut(to)
					.into_iter()
					.for_each(|node| node.attach(from, weight));
			}
		}

		graph
	}

	pub(super) fn shrink(&self, community: &[usize], count: usize) -> Self {
		let mut node = vec![Node::default(); count];
		let mut between: BTreeMap<(usize, usize), f64> = BTreeMap::new();

		for (index, (member, here)) in self.node.iter().zip(community).enumerate() {
			node.get_mut(*here).into_iter().for_each(|merged| {
				merged.self_loop += member.self_loop;
				merged.degree += member.degree;
			});

			let linked = member.adjacent.iter().filter_map(|&(peer, weight)| {
				community.get(peer).map(|there| (peer, *there, weight))
			});

			for (peer, there, weight) in linked {
				match here.cmp(&there) {
					Ordering::Equal => {
						if index < peer {
							node.get_mut(*here)
								.into_iter()
								.for_each(|merged| merged.close_loop(weight));
						}
					}
					Ordering::Less => *between.entry((*here, there)).or_default() += weight,
					Ordering::Greater => {}
				}
			}
		}

		for ((here, there), weight) in between {
			node.get_mut(here)
				.into_iter()
				.for_each(|merged| merged.adjacent.push((there, weight)));
			node.get_mut(there)
				.into_iter()
				.for_each(|merged| merged.adjacent.push((here, weight)));
		}

		let total = node.iter().map(|merged| merged.degree).sum();

		Self { node, total }
	}
}

impl Node {
	fn attach(&mut self, peer: usize, weight: f64) {
		self.adjacent.push((peer, weight));
		self.degree += weight;
	}

	const fn close_loop(&mut self, weight: f64) {
		self.self_loop = 2.0_f64.mul_add(weight, self.self_loop);
	}

	const fn loop_back(&mut self, weight: f64) {
		self.close_loop(weight);
		self.degree = 2.0_f64.mul_add(weight, self.degree);
	}
}
