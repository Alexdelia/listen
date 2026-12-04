use crate::recommend::forecast::spearman::spearman;

#[test]
fn a_raw_rating_ordered_like_the_q_correlates_fully() {
	let point = [(0, 10.0), (1, 20.0), (2, 30.0), (3, 40.0), (4, 50.0)];

	assert!((spearman(&point) - 1.0).abs() < 1e-6);
}

#[test]
fn a_raw_rating_ordered_against_the_q_correlates_negatively() {
	let point = [(0, 50.0), (1, 40.0), (2, 30.0), (3, 20.0), (4, 10.0)];

	assert!((spearman(&point) + 1.0).abs() < 1e-6);
}

#[test]
fn tied_q_share_their_rank() {
	let point = [(0, 10.0), (0, 20.0), (4, 30.0), (4, 40.0)];

	assert!(spearman(&point) > 0.85);
}

#[test]
fn too_few_points_correlate_to_nothing() {
	assert!(spearman(&[(0, 10.0)]).abs() < f32::EPSILON);
	assert!(spearman(&[]).abs() < f32::EPSILON);
}

#[test]
fn a_flat_raw_rating_correlates_to_nothing() {
	let point = [(0, 30.0), (2, 30.0), (4, 30.0)];

	assert!(spearman(&point).abs() < f32::EPSILON);
}
