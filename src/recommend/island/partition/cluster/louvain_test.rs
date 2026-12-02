use crate::recommend::island::partition::cluster::{
	louvain::of,
	test_support::{edge, group},
};

#[test]
fn two_disconnected_triangles_are_two_communities() {
	let label = of(
		6,
		&edge(&[(0, 1), (1, 2), (0, 2), (3, 4), (4, 5), (3, 5)]),
		1.0,
	);

	assert_eq!(group(&label), vec![vec![0, 1, 2], vec![3, 4, 5]]);
}

#[test]
fn two_triangles_joined_by_one_edge_stay_apart() {
	let label = of(
		6,
		&edge(&[(0, 1), (1, 2), (0, 2), (3, 4), (4, 5), (3, 5), (2, 3)]),
		1.0,
	);

	assert_eq!(group(&label), vec![vec![0, 1, 2], vec![3, 4, 5]]);
}

#[test]
fn a_clique_is_one_community() {
	let label = of(
		4,
		&edge(&[(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)]),
		1.0,
	);

	assert_eq!(group(&label).len(), 1);
}

#[test]
fn an_edgeless_graph_leaves_every_node_alone() {
	let label = of(3, &[], 1.0);

	assert_eq!(group(&label).len(), 3);
}

#[test]
fn a_higher_resolution_splits_at_least_as_much() {
	let pair = edge(&[
		(0, 1),
		(1, 2),
		(0, 2),
		(2, 3),
		(3, 4),
		(4, 5),
		(3, 5),
		(5, 6),
		(6, 7),
		(7, 8),
		(6, 8),
	]);

	let coarse = group(&of(9, &pair, 0.5)).len();
	let fine = group(&of(9, &pair, 2.0)).len();

	assert!(fine >= coarse, "coarse {coarse} fine {fine}");
}
