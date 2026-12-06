use std::fmt::{self, Display};

use serde::Serialize;

use crate::declaration::Quality;

use super::{super::count::real, actual::actual};

pub(super) const MIN_RATED: usize = 30;

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Calibration {
	Fitted {
		intercept: f32,
		slope: f32,
		rated: usize,
	},
	Uncalibrated {
		rated: usize,
	},
}

impl Calibration {
	pub(super) const fn expected(self, raw: f32) -> f32 {
		match self {
			Self::Fitted {
				intercept,
				slope,
				rated: _fitted,
			} => slope.mul_add(raw, intercept),
			Self::Uncalibrated {
				rated: _uncalibrated,
			} => raw,
		}
	}

	pub(super) fn fit(point: &[(Quality, f32)]) -> Self {
		let rated = point.len();
		if rated < MIN_RATED {
			return Self::Uncalibrated { rated };
		}

		let count = real(rated);
		let mean_raw = point.iter().map(|&(_, raw)| raw).sum::<f32>() / count;
		let mean_actual = point
			.iter()
			.map(|&(quality, _)| actual(quality))
			.sum::<f32>()
			/ count;

		let (covariance, variance) = point.iter().fold(
			(0.0_f32, 0.0_f32),
			|(covariance, variance), &(quality, raw)| {
				let delta = raw - mean_raw;
				(
					delta.mul_add(actual(quality) - mean_actual, covariance),
					delta.mul_add(delta, variance),
				)
			},
		);

		if variance <= f32::EPSILON {
			return Self::Uncalibrated { rated };
		}

		let slope = covariance / variance;
		if slope <= 0.0 {
			return Self::Uncalibrated { rated };
		}

		Self::Fitted {
			intercept: slope.mul_add(-mean_raw, mean_actual),
			slope,
			rated,
		}
	}
}

impl Display for Calibration {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match *self {
			Self::Fitted {
				intercept: _intercept,
				slope,
				rated,
			} => write!(f, "calibrated on {rated} picks, slope {slope:.2}"),
			Self::Uncalibrated { rated } => write!(f, "uncalibrated, {rated} rated picks"),
		}
	}
}
