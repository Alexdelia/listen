use crate::recommend::forecast::predict::NEUTRAL_PRIOR;

pub(in crate::recommend::forecast) fn shrunk(weight: f32, loving_fan: u16) -> f32 {
	let mass = f32::from(loving_fan).sqrt();

	weight.mul_add(50.0 * mass / (mass + NEUTRAL_PRIOR), 50.0)
}
