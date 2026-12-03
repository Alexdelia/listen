use std::io::Write as _;

use crate::screen::Screen;

#[test]
fn writes_to_stdout() {
	assert_eq!(Screen.write(b"").unwrap(), 0, "empty write reaches stdout");
}

#[test]
fn flushes_stdout() {
	Screen.flush().unwrap();
}
