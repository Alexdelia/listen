use std::os::unix::process::ExitStatusExt as _;
use std::process::ExitStatus;

use listen_process::{
	Call, Stream,
	test_support::{Reply, Script},
};

use crate::open::open;

const URL: &str = "https://musicbrainz.org/recording/1/edit";

fn replying(status: i32) -> Script {
	Script::new(vec![Reply::Status(ExitStatus::from_raw(status))])
}

#[test]
fn opens_the_url_with_xdg_open_and_silences_it() {
	let script = replying(0);

	open(&script, URL).unwrap();

	assert_eq!(
		script.calls(),
		[Call::new("xdg-open")
			.argument(URL)
			.stdout(Stream::Null)
			.stderr(Stream::Null)]
	);
}

#[test]
fn a_failing_status_names_the_url() {
	let error = open(&replying(256), URL).unwrap_err();

	assert!(
		error
			.to_string()
			.starts_with(&format!("xdg-open could not open {URL} ("))
	);
}

#[test]
fn a_program_that_cannot_run_is_reported() {
	let error = open(&Script::new(Vec::new()), URL).unwrap_err();

	assert_eq!(error.to_string(), "failed to execute xdg-open");
}
