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

#[test]
fn a_heavy_pair_stays_together_across_a_light_edge() {
	let label = of(4, &[(0, 1, 5.0_f64), (2, 3, 5.0_f64), (1, 2, 0.1_f64)], 1.0);

	assert_eq!(group(&label), vec![vec![0, 1], vec![2, 3]]);
}

#[test]
fn a_self_loop_weighs_on_its_own_node() {
	let label = of(3, &[(0, 0, 3.0_f64), (0, 1, 1.0_f64), (2, 2, 1.0_f64)], 1.0);

	assert_eq!(group(&label), vec![vec![0, 1], vec![2]]);
}

#[test]
fn a_chain_of_cliques_merges_level_after_level() {
	let pair = edge(&[
		(0, 1),
		(1, 2),
		(0, 2),
		(3, 4),
		(4, 5),
		(3, 5),
		(6, 7),
		(7, 8),
		(6, 8),
	]);

	assert_eq!(
		group(&of(9, &pair, 1.0)),
		vec![vec![0, 1, 2], vec![3, 4, 5], vec![6, 7, 8]]
	);
}

#[test]
fn equal_gains_split_a_square_the_same_way_on_every_run() {
	let square = edge(&[(0, 1), (1, 2), (2, 3), (3, 0)]);

	for _ in 0..32_u8 {
		assert_eq!(of(4, &square, 1.0), vec![0, 0, 1, 1]);
	}
}
