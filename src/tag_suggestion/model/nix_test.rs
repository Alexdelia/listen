use std::ffi::OsString;

use crate::tag_suggestion::model::{
	nix::{EXPRESSION, call, failed},
	test_support::told,
};

#[test]
fn every_nix_call_builds_the_maest_expression_with_its_log_read_as_json() {
	let built = call(&["--dry-run"]);

	assert_eq!(built.program(), "nix");
	assert_eq!(
		built.argument_slice(),
		[
			"--extra-experimental-features",
			"nix-command",
			"build",
			"--file",
			EXPRESSION,
			"--log-format",
			"internal-json",
			"--dry-run",
		]
		.map(OsString::from)
	);
	assert!(EXPRESSION.ends_with("/maest"));
}

#[test]
fn a_failure_carries_what_nix_said_and_how_to_rerun_it() {
	let log = told(&["first", "second"]);

	let report = failed("build", &log);

	assert_eq!(
		report.to_string(),
		"failed to build the tag suggestion model\nfirst\nsecond"
	);
	assert_eq!(
		report.help().map(|help| help.to_string()),
		Some(format!("rerun by hand: nix build --file {EXPRESSION}"))
	);
}
