use crate::recommend::island::partition::cluster::louvain::graph::Graph;

fn close(value: f64, expected: f64) -> bool {
	(value - expected).abs() < 1e-12
}

fn chain() -> Graph {
	Graph::of(3, &[(0, 1, 1.0), (1, 2, 2.0), (2, 2, 0.5)])
}

#[test]
fn a_graph_counts_each_edge_twice_in_its_total() {
	assert!(close(chain().total, 7.0));
}

#[test]
fn a_node_lists_its_peers_in_the_order_the_edges_came() {
	let graph = chain();

	assert_eq!(graph.node[1].adjacent, vec![(0, 1.0_f64), (2, 2.0_f64)]);
	assert_eq!(graph.node[0].adjacent, vec![(1, 1.0_f64)]);
	assert_eq!(graph.node[2].adjacent, vec![(1, 2.0_f64)]);
}

#[test]
fn a_node_degree_is_the_weight_of_its_edges_and_twice_its_self_loops() {
	let graph = chain();

	assert!(close(graph.node[0].degree, 1.0));
	assert!(close(graph.node[1].degree, 3.0));
	assert!(close(graph.node[2].degree, 3.0));
	assert!(close(graph.node[2].self_loop, 1.0));
	assert!(close(graph.node[0].self_loop, 0.0));
}

#[test]
fn shrinking_folds_the_edges_inside_a_community_into_its_self_loop() {
	let shrunk = chain().shrink(&[0, 0, 1], 2);

	assert!(close(shrunk.node[0].self_loop, 2.0));
	assert!(close(shrunk.node[1].self_loop, 1.0));
	assert!(close(shrunk.node[0].degree, 4.0));
	assert!(close(shrunk.node[1].degree, 3.0));
}

#[test]
fn shrinking_sums_the_edges_between_two_communities_once_per_side() {
	let shrunk = chain().shrink(&[0, 0, 1], 2);

	assert_eq!(shrunk.node[0].adjacent, vec![(1, 2.0_f64)]);
	assert_eq!(shrunk.node[1].adjacent, vec![(0, 2.0_f64)]);
	assert!(close(shrunk.total, 7.0));
}
