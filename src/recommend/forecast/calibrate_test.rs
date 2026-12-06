use crate::{
	declaration::Quality,
	recommend::forecast::{
		actual::actual,
		calibrate::{Calibration, MIN_RATED},
	},
};

fn on_line(count: usize, slope: f32, intercept: f32) -> Vec<(Quality, f32)> {
	(0..count)
		.map(|step| {
			let quality = Quality::try_from(step % 5).unwrap_or_default();
			(quality, (actual(quality) - intercept) / slope)
		})
		.collect()
}

#[test]
fn rated_picks_on_a_line_give_that_line_back() {
	let Calibration::Fitted {
		intercept,
		slope,
		rated,
	} = Calibration::fit(&on_line(MIN_RATED, 2.0, -60.0))
	else {
		panic!("not fitted");
	};

	assert!((slope - 2.0).abs() < 1e-3, "{slope}");
	assert!((intercept + 60.0).abs() < 1e-2, "{intercept}");
	assert_eq!(rated, MIN_RATED);
}

#[test]
fn too_few_rated_picks_leave_it_uncalibrated() {
	assert_eq!(
		Calibration::fit(&on_line(MIN_RATED - 1, 2.0, -60.0)),
		Calibration::Uncalibrated {
			rated: MIN_RATED - 1
		}
	);
}

#[test]
fn no_rated_pick_at_all_leaves_it_uncalibrated() {
	assert_eq!(
		Calibration::fit(&[]),
		Calibration::Uncalibrated { rated: 0 }
	);
}

#[test]
fn a_fit_that_falls_with_raw_is_not_trusted() {
	assert!(matches!(
		Calibration::fit(&on_line(MIN_RATED, -2.0, 160.0)),
		Calibration::Uncalibrated { rated: MIN_RATED }
	));
}

#[test]
fn rated_picks_that_all_share_one_raw_cannot_be_fitted() {
	let point: Vec<(Quality, f32)> = (0..MIN_RATED)
		.map(|step| (Quality::try_from(step % 5).unwrap_or_default(), 55.0))
		.collect();

	assert!(matches!(
		Calibration::fit(&point),
		Calibration::Uncalibrated { rated: MIN_RATED }
	));
}

#[test]
fn uncalibrated_expects_the_raw_rating() {
	let raw = 57.5;

	assert!((Calibration::Uncalibrated { rated: 0 }.expected(raw) - raw).abs() < f32::EPSILON);
}

#[test]
fn a_fitted_calibration_expects_the_line_at_the_raw_rating() {
	let fitted = Calibration::Fitted {
		intercept: -60.0,
		slope: 2.0,
		rated: 40,
	};

	assert!((fitted.expected(50.0) - 40.0).abs() < 1e-4);
}

#[test]
fn the_calibration_says_what_it_rests_on() {
	let fitted = Calibration::Fitted {
		intercept: -60.0,
		slope: 2.4,
		rated: 156,
	}
	.to_string();

	assert!(fitted.contains("156"), "{fitted}");
	assert!(fitted.contains("2.40"), "{fitted}");
	assert!(
		Calibration::Uncalibrated { rated: 12 }
			.to_string()
			.contains("uncalibrated")
	);
}
