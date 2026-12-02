use console::Style;

use crate::format::q::{q_f32_style, q_style};

#[test]
fn a_q_past_the_top_is_unstyled() {
	assert_eq!(q_style(5), Style::new());
	assert_eq!(q_f32_style(7.9), Style::new());
}

#[test]
fn each_q_keeps_its_colour() {
	assert_eq!(q_style(4), Style::new().true_color(0xfc, 0x03, 0x80));
	assert_eq!(q_f32_style(0.5), Style::new().true_color(0xd1, 0xba, 0x47));
}
