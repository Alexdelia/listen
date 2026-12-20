use indicatif::{ProgressBar, ProgressDrawTarget};

use crate::tag_suggestion::{screen::Screen, test_support::Blank};

fn blank_screen(attached: bool) -> Screen {
	Screen::new(
		Box::new(|| ProgressDrawTarget::term_like(Box::new(Blank))),
		attached,
	)
}

fn bar_on(screen: &Screen) -> ProgressBar {
	screen
		.bar(|target| Ok(ProgressBar::with_draw_target(None, target)))
		.unwrap()
}

#[test]
fn a_bar_made_while_detached_draws_nothing() {
	assert!(bar_on(&blank_screen(false)).is_hidden());
}

#[test]
fn a_bar_attached_from_the_start_shows() {
	assert!(!bar_on(&blank_screen(true)).is_hidden());
}
