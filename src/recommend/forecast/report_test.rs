use crate::{
	declaration::Source,
	recommend::forecast::{calibrate::Calibration, predict::Scored, report::of},
};

fn scored(byte: u8) -> Scored {
	Scored {
		recording_id: byte.into(),
		mbid: Source::from_bytes([byte; 16]),
		raw: 40.0,
		support: 5,
	}
}

#[test]
fn a_run_where_nothing_passes_names_the_best_candidate_rejected() {
	let judged = [(45.0, scored(1)), (30.0, scored(2))];
	let report = of(
		Calibration::Uncalibrated { rated: 0 },
		&[],
		false,
		&judged,
		0,
	);

	assert_eq!(report.passing, 0);
	assert_eq!(report.candidate, 2);
	assert_eq!(
		report.best_rejected.map(|best| best.mbid),
		Some(Source::from_bytes([1; 16]))
	);
}

#[test]
fn a_run_where_something_passes_rejects_nothing_and_caps_the_pool() {
	let judged = [(70.0, scored(1)), (60.0, scored(2))];
	let report = of(
		Calibration::Uncalibrated { rated: 0 },
		&[],
		false,
		&judged,
		2,
	);

	assert!(report.best_rejected.is_none());
	assert_eq!(report.pool, 2);
}
