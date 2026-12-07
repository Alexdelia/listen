use std::ffi::{OsStr, OsString};
use std::path::Path;

use crate::call::Call;
use crate::stream::Stream;

#[test]
fn builder_keeps_program_arguments_and_dir() {
	let call = Call::new("tar")
		.argument("-x")
		.argument_list(["-f", "a.tar"])
		.dir("/somewhere");
	assert_eq!(call.program(), OsStr::new("tar"));
	assert_eq!(
		call.argument_slice(),
		[
			OsString::from("-x"),
			OsString::from("-f"),
			OsString::from("a.tar")
		]
	);
	assert_eq!(call.dir_path(), Some(Path::new("/somewhere")));
}

#[test]
fn stdio_defaults_to_unset() {
	let call = Call::new("true");
	assert_eq!(call.dir_path(), None);
	assert_eq!(call.stdin_stream(), None);
	assert_eq!(call.stdout_stream(), None);
	assert_eq!(call.stderr_stream(), None);
}

#[test]
fn builder_keeps_each_stream() {
	let call = Call::new("true")
		.stdin(Stream::Piped)
		.stdout(Stream::Null)
		.stderr(Stream::Inherit);
	assert_eq!(call.stdin_stream(), Some(Stream::Piped));
	assert_eq!(call.stdout_stream(), Some(Stream::Null));
	assert_eq!(call.stderr_stream(), Some(Stream::Inherit));
}

#[test]
fn calls_with_the_same_content_are_equal() {
	assert_eq!(Call::new("a").argument("b"), Call::new("a").argument("b"));
	assert_ne!(Call::new("a").argument("b"), Call::new("a"));
}

#[test]
fn builder_keeps_each_variable_in_the_order_given() {
	let call = Call::new("true").env("FIRST", "1").env("SECOND", "2");
	assert_eq!(
		call.env_slice(),
		[
			(OsString::from("FIRST"), OsString::from("1")),
			(OsString::from("SECOND"), OsString::from("2"))
		]
	);
	let none: [(OsString, OsString); 0] = [];
	assert_eq!(Call::new("true").env_slice(), none);
	assert_ne!(Call::new("true").env("A", "1"), Call::new("true"));
}
