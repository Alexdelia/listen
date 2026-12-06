use crate::{
	declaration::Quality,
	recommend::forecast::band::{BAND, band},
};

#[test]
fn rated_picks_split_into_bands_by_raw_rating() {
	let point: Vec<(Quality, f32)> = (0..10_u8).map(|step| (step % 5, f32::from(step))).collect();

	let banded = band(&point);

	assert_eq!(banded.len(), BAND);
	assert!(banded.is_sorted_by(|left, right| left.raw < right.raw));
	assert_eq!(banded.iter().map(|each| each.count).sum::<usize>(), 10);
}

#[test]
fn a_band_counts_its_share_of_q0_and_of_q2_and_above() {
	let banded = band(&[(0, 1.0), (0, 2.0), (2, 3.0), (4, 4.0), (1, 5.0)]);

	assert_eq!(banded.len(), 5);
	assert!((banded[0].q0 - 1.0).abs() < 1e-6);
	assert!((banded[2].liked - 1.0).abs() < 1e-6);
}

#[test]
fn a_band_averages_what_its_picks_say() {
	let point: Vec<(Quality, f32)> = (0..10_u8)
		.map(|step| (if step % 2 == 0 { 0 } else { 4 }, f32::from(step)))
		.collect();

	let first = &band(&point)[0];

	assert_eq!(first.count, 2);
	assert!((first.raw - 0.5).abs() < 1e-6);
	assert!((first.actual - 52.5).abs() < 1e-6);
	assert!((first.q0 - 0.5).abs() < 1e-6);
	assert!((first.liked - 0.5).abs() < 1e-6);
}

#[test]
fn no_rated_pick_makes_no_band() {
	assert!(band(&[]).is_empty());
}
