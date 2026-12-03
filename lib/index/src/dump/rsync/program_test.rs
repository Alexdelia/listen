use listen_process::test_support::Script;

use crate::{
	dump::rsync::program::ran,
	test_support::reply::{failed, printed},
};

const URL: &str = "rsync://host/module/";

#[test]
fn a_successful_rsync_hands_back_what_it_printed() {
	let script = Script::new(vec![printed("listing")]);

	let out = ran(&script, &["--list-only", URL], "list", URL).unwrap();

	assert_eq!(out, b"listing");
}

#[test]
fn rsync_is_run_with_the_arguments_it_was_given_and_nothing_else() {
	let script = Script::new(vec![printed("")]);

	let out = ran(&script, &["--quiet", URL], "fetch", URL).unwrap();

	assert_eq!(out, b"");
	let call = script.calls().remove(0);
	assert_eq!(call.program(), "rsync");
	assert_eq!(call.argument_slice(), ["--quiet", URL]);
	assert_eq!(call.dir_path(), None);
	assert_eq!(call.stdin_stream(), None);
	assert_eq!(call.stdout_stream(), None);
	assert_eq!(call.stderr_stream(), None);
}

#[test]
fn a_failing_rsync_names_the_attempt_and_what_it_complained_of() {
	let script = Script::new(vec![failed(23, "  rsync: link_stat failed\n")]);

	let error = ran(&script, &["--quiet", URL], "fetch", URL).unwrap_err();

	assert_eq!(
		error.to_string(),
		"rsync could not fetch rsync://host/module/\nrsync: link_stat failed"
	);
}

#[test]
fn an_rsync_that_cannot_start_points_to_the_dev_shell() {
	let script = Script::new(Vec::new());

	let error = ran(&script, &["--quiet", URL], "fetch", URL).unwrap_err();

	assert_eq!(
		error.to_string(),
		"failed to execute rsync\nno reply left for rsync"
	);
	assert_eq!(
		error.help().map(|help| help.to_string()),
		Some("rsync downloads the dump, it comes with the nix dev shell".to_owned())
	);
}
