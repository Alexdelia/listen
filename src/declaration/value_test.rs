use crate::declaration::{
	Q_MAX,
	value::{from_q, weight},
};

#[test]
fn the_neutral_rating_neither_attracts_nor_repels() {
	assert!(weight(1).abs() < f32::EPSILON);
}

#[test]
fn a_disliked_recording_repels() {
	assert!(weight(0) < 0.0);
}

#[test]
fn a_liked_recording_attracts_more_the_higher_its_q() {
	for quality in 2..=Q_MAX {
		assert!(weight(quality) > 0.0, "q{quality}");
		assert!(weight(quality) > weight(quality - 1), "q{quality}");
	}
}

#[test]
fn the_best_rating_reaches_full_attraction() {
	assert!((weight(Q_MAX) - 1.0).abs() < f32::EPSILON);
}

#[test]
fn every_weight_comes_from_the_rating_table() {
	for quality in 0..=Q_MAX {
		let expected = (f32::from(from_q(quality)) - 50.0) / 50.0;
		assert!(
			(weight(quality) - expected).abs() < f32::EPSILON,
			"q{quality}"
		);
	}
}

#[test]
fn each_quality_rates_as_its_listenbrainz_value() {
	assert_eq!(
		(0..=Q_MAX).map(from_q).collect::<Vec<_>>(),
		[5, 50, 70, 90, 100]
	);
}

#[test]
fn a_quality_past_the_top_rates_as_the_top() {
	assert_eq!(from_q(Q_MAX + 1), from_q(Q_MAX));
	assert_eq!(from_q(u8::MAX), 100);
}
