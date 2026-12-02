use std::fmt::{self, Display};

use serde::Serialize;

use crate::declaration::{Q, value};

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
	pub(super) fn fit(point: &[(Q, f32)]) -> Self {
		let rated = point.len();
		if rated < MIN_RATED {
			return Self::Uncalibrated { rated };
		}

		let count = real(rated);
		let mean_raw = point.iter().map(|(_, raw)| raw).sum::<f32>() / count;
		let mean_actual = point.iter().map(|(q, _)| actual(*q)).sum::<f32>() / count;

		let (covariance, variance) =
			point
				.iter()
				.fold((0.0f32, 0.0f32), |(covariance, variance), (q, raw)| {
					let spread = raw - mean_raw;
					(
						spread.mul_add(actual(*q) - mean_actual, covariance),
						spread.mul_add(spread, variance),
					)
				});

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

	pub(super) const fn expected(self, raw: f32) -> f32 {
		match self {
			Self::Fitted {
				intercept, slope, ..
			} => slope.mul_add(raw, intercept),
			Self::Uncalibrated { .. } => raw,
		}
	}
}

impl Display for Calibration {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Self::Fitted { slope, rated, .. } => {
				write!(f, "calibrated on {rated} picks, slope {slope:.2}")
			}
			Self::Uncalibrated { rated } => write!(f, "uncalibrated, {rated} rated picks"),
		}
	}
}

pub(super) fn actual(q: Q) -> f32 {
	f32::from(value::from_q(q))
}

#[expect(
	clippy::cast_precision_loss,
	reason = "a count of rated picks, orders of magnitude below the f32 mantissa"
)]
pub(super) const fn real(count: usize) -> f32 {
	count as f32
}
