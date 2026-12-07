use console::Style;

use crate::declaration::Quality;

pub(crate) const fn q_style(quality: Quality) -> Style {
	match quality {
		0 => hex(0xd1_ba_47),
		1 => hex(0xa1_d1_47),
		2 => hex(0x47_d1_60),
		3 => hex(0x81_47_d1),
		4 => hex(0xfc_03_80),
		_ => Style::new(),
	}
}

pub(crate) fn q_f32_style(quality: f32) -> Style {
	let reached = (1..=u8::MAX)
		.take_while(|&step| quality >= f32::from(step))
		.last()
		.unwrap_or_default();

	q_style(reached)
}

const fn hex(rgb: u32) -> Style {
	let [_, red, green, blue] = rgb.to_be_bytes();
	Style::new().true_color(red, green, blue)
}
