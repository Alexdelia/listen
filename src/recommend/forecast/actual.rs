use crate::declaration::{Q, value};

pub(super) fn actual(quality: Q) -> f32 {
	f32::from(value::from_q(quality))
}
