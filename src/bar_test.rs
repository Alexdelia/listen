use indicatif::{ProgressBar, ProgressDrawTarget};

use crate::bar::{byte_template, message_template, spinner, template, ticking};

const BROKEN_TITLE: &str = "{}";
const FAILURE: &str = "failed to create progress style";

#[test]
fn every_template_builds() {
	for built in [
		template("fetch", "green"),
		byte_template("weights", "cyan"),
		message_template("model", "cyan"),
	] {
		built.map(drop).unwrap();
	}
}

#[test]
fn a_broken_title_is_refused_by_every_template() {
	for built in [
		template(BROKEN_TITLE, "green").map(drop),
		byte_template(BROKEN_TITLE, "green").map(drop),
		message_template(BROKEN_TITLE, "green").map(drop),
	] {
		assert_eq!(built.unwrap_err().to_string(), FAILURE);
	}
}

#[test]
fn a_spinner_ticks_on_its_own() {
	let bar = spinner("genre", "cyan", ProgressDrawTarget::hidden()).unwrap();

	assert!(!bar.is_finished());
	bar.finish_and_clear();
}

#[test]
fn a_broken_title_is_refused_by_the_spinner() {
	assert_eq!(
		spinner(BROKEN_TITLE, "cyan", ProgressDrawTarget::hidden())
			.map(drop)
			.unwrap_err()
			.to_string(),
		FAILURE
	);
}

#[test]
fn a_ticking_bar_stays_the_same_bar() {
	let bar = ticking(ProgressBar::new(7));

	assert_eq!(bar.length(), Some(7));
	bar.finish_and_clear();
}
