use std::io::{self, Read, Write};
use std::process::ExitStatus;

pub trait Running: Send {
	fn kill(&mut self) -> io::Result<()>;
	fn stderr(&mut self) -> Option<Box<dyn Read + Send>>;
	fn stdin(&mut self) -> Option<Box<dyn Write + Send>>;
	fn stdout(&mut self) -> Option<Box<dyn Read + Send>>;
	fn wait(&mut self) -> io::Result<ExitStatus>;
}
