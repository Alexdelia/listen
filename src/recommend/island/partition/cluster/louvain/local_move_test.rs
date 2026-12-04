use crate::recommend::island::partition::cluster::louvain::{graph::Graph, local_move::local_move};

fn square() -> Graph {
	Graph::of(4, &[(0, 1, 1.0), (1, 2, 1.0), (2, 3, 1.0), (3, 0, 1.0)])
}

#[test]
fn a_graph_without_edge_moves_nothing() {
	assert_eq!(local_move(&Graph::of(3, &[]), 1.0), (vec![0, 1, 2], 3));
}

#[test]
fn two_disconnected_triangles_settle_in_two_communities() {
	let graph = Graph::of(
		6,
		&[
			(0, 1, 1.0_f64),
			(1, 2, 1.0_f64),
			(0, 2, 1.0_f64),
			(3, 4, 1.0_f64),
			(4, 5, 1.0_f64),
			(3, 5, 1.0_f64),
		],
	);
	let (community, count) = local_move(&graph, 1.0);

	assert_eq!(count, 2);
	assert_eq!(community[0], community[1]);
	assert_eq!(community[1], community[2]);
	assert_eq!(community[3], community[4]);
	assert_ne!(community[0], community[3]);
}

#[test]
fn communities_are_numbered_in_the_order_their_first_node_appears() {
	assert_eq!(local_move(&square(), 1.0), (vec![0, 0, 1, 1], 2));
}

#[test]
fn equal_gains_go_to_the_lowest_community_on_every_run() {
	for _ in 0..32_u8 {
		assert_eq!(local_move(&square(), 1.0), (vec![0, 0, 1, 1], 2));
	}
}

#[test]
fn a_resolution_high_enough_keeps_every_node_alone() {
	assert_eq!(local_move(&square(), 100.0), (vec![0, 1, 2, 3], 4));
}
