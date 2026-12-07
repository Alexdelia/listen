use crate::recommend::count::{real, wide};

#[test]
fn a_small_count_is_its_exact_float() {
	for (count, float) in [
		(0, 0.0),
		(30, 30.0),
		(0xFFFF, 65_535.0),
		(0x1_0000, 65_536.0),
	] {
		assert!((real(count) - float).abs() < f32::EPSILON, "{count}");
	}
}

#[test]
fn a_count_past_the_float_mantissa_rounds_to_the_nearest_even() {
	assert!((real(0x0100_0001) - 16_777_216.0).abs() < f32::EPSILON);
	assert!((real(0x0100_0003) - 16_777_220.0).abs() < f32::EPSILON);
}

#[test]
fn a_count_beyond_u32_saturates_at_the_u32_ceiling() {
	let ceiling = usize::try_from(u32::MAX).unwrap();

	assert!((real(usize::MAX) - real(ceiling)).abs() < f32::EPSILON);
	assert!((real(ceiling) - 2.0_f32.powi(32)).abs() < f32::EPSILON);
}

#[test]
fn a_wide_count_is_its_exact_double_up_to_the_u32_ceiling() {
	let exact: [(usize, f64); 4] = [
		(0, 0.0),
		(1, 1.0),
		(0x0100_0001, 16_777_217.0),
		(0xFFFF_FFFF, 4_294_967_295.0),
	];

	for (count, double) in exact {
		assert!((wide(count) - double).abs() < f64::EPSILON, "{count}");
	}
}

#[test]
fn a_wide_count_beyond_u32_saturates_at_the_u32_ceiling() {
	assert!((wide(usize::MAX) - 4_294_967_295.0).abs() < f64::EPSILON);
}
