const WORD: f32 = 65_536.0;

pub(super) fn real(count: usize) -> f32 {
	let [high_top, high_bottom, low_top, low_bottom] =
		u32::try_from(count).unwrap_or(u32::MAX).to_be_bytes();

	f32::from(u16::from_be_bytes([high_top, high_bottom]))
		.mul_add(WORD, f32::from(u16::from_be_bytes([low_top, low_bottom])))
}

pub(super) fn wide(count: usize) -> f64 {
	f64::from(u32::try_from(count).unwrap_or(u32::MAX))
}
