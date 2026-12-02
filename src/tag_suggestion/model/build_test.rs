use indicatif::ProgressBar;

use crate::tag_suggestion::model::{
	build::{compiles_nccl, fingerprint, follow},
	log::Log,
};

#[test]
fn the_fingerprint_is_the_same_for_the_same_expression() {
	assert_eq!(fingerprint(), fingerprint());
	assert_eq!(fingerprint().len(), 16);
}

fn planning(build: &[&str]) -> Log {
	let mut planned = Log::default();
	planned.build = build.iter().map(ToString::to_string).collect();

	planned
}

#[test]
fn only_a_plan_building_nccl_is_announced_as_the_long_build() {
	assert!(compiles_nccl(&planning(&[
		"maest",
		"cuda13.4-nccl-2.32.3-1"
	])));
	assert!(compiles_nccl(&planning(&["nccl-2.27"])));
	assert!(!compiles_nccl(&planning(&[
		"maest",
		"cuda13.4-libcublas-13.1"
	])));
	assert!(!compiles_nccl(&planning(&[])));
}

#[test]
fn a_line_that_is_not_utf8_does_not_stop_the_build_log_from_being_followed() {
	let mut stderr = b"\xff\xfe broken\n".to_vec();
	stderr.extend_from_slice(br#"@nix {"action":"msg","msg":"after the broken line"}"#);
	let mut log = Log::default();

	follow(stderr.as_slice(), &mut log, &ProgressBar::hidden()).unwrap();

	assert_eq!(log.said, ["after the broken line"]);
}
