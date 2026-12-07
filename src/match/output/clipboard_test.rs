use std::{ffi::OsString, os::unix::process::ExitStatusExt as _, process::ExitStatus};

use listen_process::test_support::{Reply, Script};

use crate::r#match::output::clipboard::copy;

#[test]
fn the_text_is_handed_to_wl_copy_with_the_streams_it_inherits() {
	let script = Script::new(vec![Reply::Status(ExitStatus::from_raw(0))]);

	copy(&script, "https://music.youtube.com/watch?v=song").unwrap();

	let call = &script.calls()[0];
	assert_eq!(call.program(), "wl-copy");
	assert_eq!(
		call.argument_slice(),
		[OsString::from("https://music.youtube.com/watch?v=song")]
	);
	assert_eq!(call.stdin_stream(), None);
	assert_eq!(call.stdout_stream(), None);
	assert_eq!(call.stderr_stream(), None);
}

#[test]
fn a_wl_copy_that_fails_is_not_an_error() {
	let script = Script::new(vec![Reply::Status(ExitStatus::from_raw(256))]);

	copy(&script, "text").unwrap();
}

#[test]
fn a_wl_copy_that_cannot_run_is_an_error() {
	let error = copy(&Script::new(Vec::new()), "text").unwrap_err();

	assert_eq!(error.to_string(), "failed to execute wl-copy");
}
