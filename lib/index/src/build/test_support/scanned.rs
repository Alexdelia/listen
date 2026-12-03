use std::{
	fs,
	io::{self, Write},
	path::{Path, PathBuf},
};

use listen_clock::Clock;

use crate::{
	build::{library, scan::Scan, seed},
	dump::Listen,
};

use crate::test_support::listen_dump::declaration;

pub(in crate::build) fn quiet() -> &'static mut (dyn Write + Send) {
	Box::leak(Box::new(io::sink()))
}

pub(in crate::build) fn scanned<'clock>(
	clock: &'clock dyn Clock,
	dir: &Path,
	listen: &Listen,
) -> (Scan<'clock>, PathBuf) {
	let work = dir.join("work");
	fs::create_dir_all(&work).unwrap();

	let scan = Scan::of(&work, &listen.dir, clock, false, quiet()).unwrap();
	seed::declare(&scan, &declaration()).unwrap();
	let library = library::of(&scan).unwrap();

	(scan, library)
}
