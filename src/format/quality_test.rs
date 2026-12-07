use console::Style;

use crate::format::quality::{q_f32_style, q_style};

fn coloured(red: u8, green: u8, blue: u8) -> Style {
	Style::new().true_color(red, green, blue)
}

#[test]
fn a_q_past_the_top_is_unstyled() {
	assert_eq!(q_style(5), Style::new());
	assert_eq!(q_f32_style(7.9), Style::new());
}

#[test]
fn each_q_keeps_its_colour() {
	assert_eq!(q_style(0), coloured(0xd1, 0xba, 0x47));
	assert_eq!(q_style(1), coloured(0xa1, 0xd1, 0x47));
	assert_eq!(q_style(2), coloured(0x47, 0xd1, 0x60));
	assert_eq!(q_style(3), coloured(0x81, 0x47, 0xd1));
	assert_eq!(q_style(4), coloured(0xfc, 0x03, 0x80));
	assert_eq!(q_f32_style(0.5), q_style(0));
}

#[test]
fn an_average_q_takes_the_colour_of_the_q_it_reached() {
	assert_eq!(q_f32_style(1.0), q_style(1));
	assert_eq!(q_f32_style(3.999), q_style(3));
	assert_eq!(q_f32_style(4.5), q_style(4));
}

#[test]
fn an_average_q_below_zero_or_not_a_number_takes_the_lowest_colour() {
	assert_eq!(q_f32_style(-1.5), q_style(0));
	assert_eq!(q_f32_style(f32::NEG_INFINITY), q_style(0));
	assert_eq!(q_f32_style(f32::NAN), q_style(0));
}

#[test]
fn an_average_q_at_or_past_five_is_unstyled() {
	assert_eq!(q_f32_style(5.0), Style::new());
	assert_eq!(q_f32_style(1e9), Style::new());
	assert_eq!(q_f32_style(f32::INFINITY), Style::new());
}
