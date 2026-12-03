use std::fs::File;

use console::Term;
use rustix::{
	fs::{Mode, OFlags, open},
	pty::{OpenptFlags, grantpt, openpt, ptsname, unlockpt},
	stdio::dup2_stdin,
};

pub(crate) fn pty_as_stdin() -> (File, Term) {
	let controller = openpt(OpenptFlags::RDWR | OpenptFlags::NOCTTY).expect("pty controller opens");
	grantpt(&controller).expect("pty is granted");
	unlockpt(&controller).expect("pty is unlocked");
	let name = ptsname(&controller, Vec::new()).expect("pty has a name");

	let side = File::from(
		open(
			name.as_c_str(),
			OFlags::RDWR | OFlags::NOCTTY,
			Mode::empty(),
		)
		.expect("pty side opens"),
	);
	dup2_stdin(&side).expect("stdin becomes the pty");
	let write = side.try_clone().expect("pty side clones");

	(File::from(controller), Term::read_write_pair(side, write))
}
