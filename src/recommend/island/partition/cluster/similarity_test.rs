use crate::recommend::island::partition::cluster::{similarity::similarity, test_support::seeded};

#[test]
fn identical_audiences_are_perfectly_similar() {
	let seed = seeded(&[&[1, 2, 3], &[1, 2, 3]]);
	let similarity = similarity(&seed, 4);

	assert!((similarity.of(0, 1) - 1.0).abs() < 1e-6_f64);
}

#[test]
fn disjoint_audiences_are_not_similar_at_all() {
	let seed = seeded(&[&[1, 2], &[3, 4]]);
	let similarity = similarity(&seed, 5);

	assert!(similarity.of(0, 1).abs() < f64::EPSILON);
}

#[test]
fn a_restricted_matrix_holds_only_the_seeds_it_kept() {
	let seed = seeded(&[&[1, 2, 3], &[1, 2, 3], &[9], &[1, 2, 3]]);
	let similarity = similarity(&seed, 10).restrict(&[0, 3]);

	assert_eq!(similarity.seed(), 2);
}

#[test]
fn a_restricted_matrix_keeps_what_the_seeds_it_kept_were_worth_to_each_other() {
	let seed = seeded(&[&[1, 2, 3], &[9], &[2, 3, 4]]);
	let full = similarity(&seed, 10);
	let restricted = full.restrict(&[0, 2]);

	assert!((restricted.of(0, 1) - full.of(0, 2)).abs() < f64::EPSILON);
	assert!((restricted.of(1, 0) - full.of(2, 0)).abs() < f64::EPSILON);
}

#[test]
fn a_seed_left_out_takes_its_edges_with_it() {
	let seed = seeded(&[&[1, 2], &[1, 2], &[1, 2]]);
	let restricted = similarity(&seed, 4).restrict(&[0, 2]);

	assert_eq!(restricted.edge(0.15).len(), 1);
}

#[test]
fn similarity_is_symmetric() {
	let seed = seeded(&[&[1, 2, 3], &[2, 3, 4], &[9]]);
	let similarity = similarity(&seed, 10);

	for row in 0..3 {
		for column in 0..3 {
			assert!((similarity.of(row, column) - similarity.of(column, row)).abs() < f64::EPSILON);
		}
	}
}

fn close(value: f64, expected: f64) -> bool {
	(value - expected).abs() < 1e-12
}

#[test]
fn the_cosine_of_two_audiences_is_their_overlap_over_the_geometric_mean_of_their_sizes() {
	let seed = seeded(&[&[1, 2, 3], &[2, 3, 4]]);
	let similarity = similarity(&seed, 5);

	assert!(close(similarity.of(0, 1), 2.0 / 3.0));
	assert!(close(similarity.of(1, 0), 2.0 / 3.0));
}

#[test]
fn audiences_spread_over_several_words_still_overlap() {
	let seed = seeded(&[&[0, 64, 128], &[64, 128]]);
	let similarity = similarity(&seed, 130);

	assert!(close(similarity.of(0, 1), 2.0 / 6.0_f64.sqrt()));
}

#[test]
fn a_listener_on_each_side_of_a_word_boundary_overlaps_only_where_they_meet() {
	let seed = seeded(&[&[63], &[63, 64], &[64]]);
	let similarity = similarity(&seed, 65);

	assert!(close(similarity.of(0, 1), 1.0 / 2.0_f64.sqrt()));
	assert!(close(similarity.of(1, 2), 1.0 / 2.0_f64.sqrt()));
	assert!(close(similarity.of(0, 2), 0.0));
}

#[test]
fn a_seed_nobody_listens_to_is_similar_to_nothing() {
	let seed = seeded(&[&[1, 2], &[], &[1]]);
	let similarity = similarity(&seed, 3);

	assert!(close(similarity.of(0, 1), 0.0));
	assert!(close(similarity.of(1, 0), 0.0));
	assert!(close(similarity.of(1, 2), 0.0));
	assert!(close(similarity.of(0, 2), 1.0 / 2.0_f64.sqrt()));
}

#[test]
fn a_library_without_user_has_nothing_similar() {
	let seed = seeded(&[&[], &[]]);
	let similarity = similarity(&seed, 0);

	assert_eq!(similarity.seed(), 2);
	assert_eq!(similarity.edge(0.15), []);
}

#[test]
fn a_library_without_seed_has_no_edge() {
	let similarity = similarity(&[], 3);

	assert_eq!(similarity.seed(), 0);
	assert_eq!(similarity.edge(0.0), []);
}

#[test]
fn edges_come_in_pair_order_with_their_weight() {
	let seed = seeded(&[&[1, 2, 3], &[1, 2, 3], &[3], &[1, 2, 3, 4]]);
	let edge = similarity(&seed, 5).edge(0.6);

	let pair: Vec<(usize, usize)> = edge.iter().map(|&(from, to, _)| (from, to)).collect();
	assert_eq!(pair, vec![(0, 1), (0, 3), (1, 3)]);
	assert!(close(edge[0].2, 1.0));
	assert!(close(edge[1].2, 3.0 / 12.0_f64.sqrt()));
	assert!(close(edge[2].2, 3.0 / 12.0_f64.sqrt()));
}

#[test]
fn an_edge_exactly_at_the_threshold_is_kept() {
	let seed = seeded(&[&[1, 2], &[1, 2]]);

	assert_eq!(similarity(&seed, 3).edge(1.0).len(), 1);
}

#[test]
fn a_seed_is_not_similar_to_itself() {
	let seed = seeded(&[&[1, 2], &[1, 2]]);
	let similarity = similarity(&seed, 3);

	assert!(close(similarity.of(0, 0), 0.0));
	assert!(close(similarity.of(1, 1), 0.0));
}
