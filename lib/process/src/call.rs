use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

use crate::stream::Stream;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Call {
	argument_list: Vec<OsString>,
	dir: Option<PathBuf>,
	env_list: Vec<(OsString, OsString)>,
	program: OsString,
	stderr: Option<Stream>,
	stdin: Option<Stream>,
	stdout: Option<Stream>,
}

impl Call {
	#[must_use = "the call is moved in, only the returned one holds the argument"]
	pub fn argument<A>(mut self, argument: A) -> Self
	where
		A: Into<OsString>,
	{
		self.argument_list.push(argument.into());
		self
	}

	#[must_use = "the call is moved in, only the returned one holds the arguments"]
	pub fn argument_list<I, A>(mut self, list: I) -> Self
	where
		I: IntoIterator<Item = A>,
		A: Into<OsString>,
	{
		self.argument_list.extend(list.into_iter().map(Into::into));
		self
	}

	#[must_use = "reading the arguments does not run the call"]
	pub fn argument_slice(&self) -> &[OsString] {
		&self.argument_list
	}

	#[must_use = "the call is moved in, only the returned one runs in the directory"]
	pub fn dir<D>(mut self, dir: D) -> Self
	where
		D: Into<PathBuf>,
	{
		self.dir = Some(dir.into());
		self
	}

	#[must_use = "reading the directory does not change it, `dir` does"]
	pub fn dir_path(&self) -> Option<&Path> {
		self.dir.as_deref()
	}

	#[must_use = "the call is moved in, only the returned one holds the variable"]
	pub fn env<K, V>(mut self, key: K, value: V) -> Self
	where
		K: Into<OsString>,
		V: Into<OsString>,
	{
		self.env_list.push((key.into(), value.into()));
		self
	}

	#[must_use = "reading the variables does not set one, `env` does"]
	pub fn env_slice(&self) -> &[(OsString, OsString)] {
		&self.env_list
	}

	#[must_use = "a call runs nothing until it is handed to a `Run`"]
	pub fn new<P>(program: P) -> Self
	where
		P: Into<OsString>,
	{
		Self {
			argument_list: Vec::new(),
			dir: None,
			env_list: Vec::new(),
			program: program.into(),
			stderr: None,
			stdin: None,
			stdout: None,
		}
	}

	#[must_use = "reading the program does not run it"]
	pub fn program(&self) -> &OsStr {
		&self.program
	}

	#[must_use = "the call is moved in, only the returned one redirects stderr"]
	pub const fn stderr(mut self, stream: Stream) -> Self {
		self.stderr = Some(stream);
		self
	}

	#[must_use = "reading the stream does not redirect stderr, `stderr` does"]
	pub const fn stderr_stream(&self) -> Option<Stream> {
		self.stderr
	}

	#[must_use = "the call is moved in, only the returned one redirects stdin"]
	pub const fn stdin(mut self, stream: Stream) -> Self {
		self.stdin = Some(stream);
		self
	}

	#[must_use = "reading the stream does not redirect stdin, `stdin` does"]
	pub const fn stdin_stream(&self) -> Option<Stream> {
		self.stdin
	}

	#[must_use = "the call is moved in, only the returned one redirects stdout"]
	pub const fn stdout(mut self, stream: Stream) -> Self {
		self.stdout = Some(stream);
		self
	}

	#[must_use = "reading the stream does not redirect stdout, `stdout` does"]
	pub const fn stdout_stream(&self) -> Option<Stream> {
		self.stdout
	}
}
