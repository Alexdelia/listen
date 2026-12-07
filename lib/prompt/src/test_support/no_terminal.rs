use std::fs::File;

use console::Term;

pub(crate) fn no_terminal() -> Term {
	let null = || {
		File::options()
			.read(true)
			.write(true)
			.open("/dev/null")
			.expect("/dev/null opens")
	};

	Term::read_write_pair(null(), null())
}
