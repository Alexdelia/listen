use crate::recommend::island::partition::cluster::{similarity::similarity, test_support::seeded};

#[test]
fn identical_audiences_are_perfectly_similar() {
	let seed = seeded(&[&[1, 2, 3], &[1, 2, 3]]);
	let similarity = similarity(&seed, 4);

	assert!((similarity.of(0, 1) - 1.0).abs() < 1e-6);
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

	for a in 0..3 {
		for b in 0..3 {
			assert!((similarity.of(a, b) - similarity.of(b, a)).abs() < f64::EPSILON);
		}
	}
}
