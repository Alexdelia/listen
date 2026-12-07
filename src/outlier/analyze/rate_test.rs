use std::{collections::BTreeMap, iter::empty};

use crate::outlier::analyze::rate::{median_per_q, nearest_q, rate};

#[test]
fn a_rate_is_the_listens_over_the_days_and_a_day_at_least() {
	assert_eq!(rate(6, 3), 2.0_f64);
	assert_eq!(rate(6, 0), 6.0_f64);
}

#[test]
fn the_median_of_an_odd_count_is_the_one_in_the_middle() {
	let median = median_per_q([(4, 9.0_f64), (4, 1.0_f64), (4, 3.0_f64)].into_iter());

	assert_eq!(median, BTreeMap::from([(4, 3.0_f64)]));
}

#[test]
fn the_median_of_an_even_count_is_the_midpoint_of_the_two_in_the_middle() {
	let median =
		median_per_q([(4, 8.0_f64), (4, 1.0_f64), (4, 3.0_f64), (4, 20.0_f64)].into_iter());

	assert_eq!(median, BTreeMap::from([(4, 5.5_f64)]));
}

#[test]
fn each_q_has_a_median_of_its_own() {
	let median = median_per_q([(1, 0.5_f64), (4, 2.0_f64), (1, 1.5_f64)].into_iter());

	assert_eq!(median, BTreeMap::from([(1, 1.0_f64), (4, 2.0_f64)]));
}

#[test]
fn no_observation_has_no_median() {
	assert!(median_per_q(empty()).is_empty());
}

#[test]
fn the_nearest_q_is_the_one_whose_median_is_closest_to_the_rate() {
	let median = BTreeMap::from([(1, 0.1_f64), (2, 0.5_f64), (4, 2.0_f64)]);

	assert_eq!(nearest_q(&median, 0.2), Some(1));
	assert_eq!(nearest_q(&median, 0.4), Some(2));
	assert_eq!(nearest_q(&median, 9.0), Some(4));
}

#[test]
fn no_median_has_no_nearest_q() {
	assert_eq!(nearest_q(&BTreeMap::new(), 1.0), None);
}
