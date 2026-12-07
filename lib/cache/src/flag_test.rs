use crate::flag::{enabled, enabled_or, enabled_or_by};

fn enabled_by(value: Option<&str>) -> bool {
	enabled_or_by(value, false)
}

#[test]
fn an_unset_or_blank_flag_is_off() {
	assert!(!enabled_by(None));
	assert!(!enabled_by(Some("")));
	assert!(!enabled_by(Some("  ")));
}

#[test]
fn every_false_spelling_is_off_whatever_its_case_or_padding() {
	for value in ["0", "false", "no", "off", "FALSE", " Off ", "No"] {
		assert!(!enabled_by(Some(value)), "{value:?}");
	}
}

#[test]
fn an_unset_or_blank_default_on_flag_is_on() {
	assert!(enabled_or_by(None, true));
	assert!(enabled_or_by(Some("  "), true));
}

#[test]
fn a_default_on_flag_turns_off_on_any_false_spelling() {
	for value in ["0", "false", "no", "off", " Off "] {
		assert!(!enabled_or_by(Some(value), true), "{value:?}");
	}
}

#[test]
fn anything_else_turns_the_flag_on() {
	for value in ["true", "1", "yes", "TRUE", " on "] {
		assert!(enabled_by(Some(value)), "{value:?}");
	}
}

#[test]
fn a_flag_no_environment_sets_is_off() {
	assert!(!enabled("LISTEN_CACHE_FLAG_NEVER_SET"));
}

#[test]
fn a_flag_no_environment_sets_takes_its_default() {
	assert!(enabled_or("LISTEN_CACHE_FLAG_NEVER_SET", true));
	assert!(!enabled_or("LISTEN_CACHE_FLAG_NEVER_SET", false));
}
