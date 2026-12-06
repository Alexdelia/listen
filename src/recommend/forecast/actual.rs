use crate::declaration::{Quality, value};

pub(super) fn actual(quality: Quality) -> f32 {
	f32::from(value::from_q(quality))
}
