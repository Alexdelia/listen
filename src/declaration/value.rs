use super::{Q, Q_MAX};

pub(crate) type Value = u8;

const VALUE: [Value; Q_MAX as usize + 1] = [
	5,   // 0.25
	50,  // 2.5
	70,  // 3.5
	90,  // 4.5
	100, // 5
];

pub(crate) const NEUTRAL: Value = 50;

pub(crate) const fn from_q(q: Q) -> Value {
	VALUE[q as usize]
}

pub(crate) fn weight(q: Q) -> f32 {
	(f32::from(from_q(q)) - f32::from(NEUTRAL)) / f32::from(NEUTRAL)
}
