use crate::{
	declaration::Q,
	recommend::forecast::backtest::{BAND, Band, band, spearman},
};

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
fn rated_picks_split_into_bands_by_raw_rating() {
	let point: Vec<(Q, f32)> = (0..10u8).map(|step| (step % 5, f32::from(step))).collect();

	let band = band(&point);

	assert_eq!(band.len(), BAND);
	assert!(band.windows(2).all(|pair| pair[0].raw < pair[1].raw));
	assert_eq!(band.iter().map(|band| band.count).sum::<usize>(), 10);
}

#[test]
fn a_band_counts_its_share_of_q0_and_of_q2_and_above() {
	let band = band(&[(0, 1.0), (0, 2.0), (2, 3.0), (4, 4.0), (1, 5.0)]);
	let all: Vec<&Band> = band.iter().collect();

	assert_eq!(all.len(), 5);
	assert!((all[0].q0 - 1.0).abs() < 1e-6);
	assert!((all[2].liked - 1.0).abs() < 1e-6);
}
