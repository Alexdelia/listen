use indicatif::{ProgressBar, ProgressDrawTarget};

use crate::{tag_suggestion::screen::Screen, world::test_support::mute};

fn muted_screen(attached: bool) -> Screen {
	Screen::new(
		Box::new(|| ProgressDrawTarget::term_like(Box::new(mute()))),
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
	let screen = muted_screen(false);

	assert!(bar_on(&screen).is_hidden());
}

#[test]
fn a_bar_made_while_detached_shows_once_attached() {
	let screen = muted_screen(false);
	let bar = bar_on(&screen);

	screen.attach();

	assert!(!bar.is_hidden());
}

#[test]
fn a_bar_made_after_attaching_shows() {
	let screen = muted_screen(false);
	screen.attach();

	assert!(!bar_on(&screen).is_hidden());
}

#[test]
fn a_bar_attached_from_the_start_shows() {
	assert!(!bar_on(&muted_screen(true)).is_hidden());
}

#[test]
fn a_bar_cleared_while_detached_stays_hidden_once_attached() {
	let screen = muted_screen(false);
	let bar = bar_on(&screen);
	bar.finish_and_clear();

	screen.attach();

	assert!(bar.is_hidden());
}
