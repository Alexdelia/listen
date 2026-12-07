use std::fs::File;

use console::Term;

pub(in crate::recommend::island) fn mute() -> Term {
	let null = File::options()
		.read(true)
		.write(true)
		.open("/dev/null")
		.expect("the null device opens");

	Term::read_write_pair(null.try_clone().expect("the null device is cloned"), null)
}
