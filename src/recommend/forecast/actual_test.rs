use crate::recommend::forecast::actual::actual;

#[test]
fn a_q_reads_as_its_declared_value() {
	for (quality, value) in [(0, 5.0), (1, 50.0), (2, 70.0), (3, 90.0), (4, 100.0)] {
		assert!((actual(quality) - value).abs() < f32::EPSILON, "q{quality}");
	}
}
