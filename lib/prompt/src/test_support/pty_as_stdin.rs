use std::{fs::File, io};

use console::Term;
use rustix::{
	fd::OwnedFd,
	fs::{Mode, OFlags, open},
	pty::{OpenptFlags, grantpt, openpt, ptsname, unlockpt},
	stdio::dup2_stdin,
};

pub fn pty_as_stdin() -> io::Result<(File, Term)> {
	openpt(OpenptFlags::RDWR | OpenptFlags::NOCTTY)
		.map_err(io::Error::from)
		.and_then(attach)
}

fn attach(controller: OwnedFd) -> io::Result<(File, Term)> {
	grantpt(&controller)
		.and_then(|()| unlockpt(&controller))
		.and_then(|()| ptsname(&controller, Vec::new()))
		.and_then(|name| {
			open(
				name.as_c_str(),
				OFlags::RDWR | OFlags::NOCTTY,
				Mode::empty(),
			)
		})
		.and_then(|side| dup2_stdin(&side).map(|()| File::from(side)))
		.map_err(io::Error::from)
		.and_then(|side| side.try_clone().map(|write| (side, write)))
		.map(|(side, write)| (File::from(controller), Term::read_write_pair(side, write)))
}
