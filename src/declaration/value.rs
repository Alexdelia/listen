use super::Quality;

pub(crate) const NEUTRAL: Value = 50;

pub(crate) type Value = u8;

pub(crate) const fn from_q(quality: Quality) -> Value {
	match quality {
		0 => 5,
		1 => 50,
		2 => 70,
		3 => 90,
		_ => 100,
	}
}

pub(crate) fn weight(quality: Quality) -> f32 {
	(f32::from(from_q(quality)) - f32::from(NEUTRAL)) / f32::from(NEUTRAL)
}
