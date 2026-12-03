use std::{
	fs,
	path::{Path, PathBuf},
};

use listen_clock::Clock;

use crate::{
	build::{library, scan::Scan, seed},
	dump::Listen,
};

use super::dump::declaration;

pub(in crate::build) fn scanned<'clock>(
	clock: &'clock dyn Clock,
	dir: &Path,
	listen: &Listen,
) -> (Scan<'clock>, PathBuf) {
	let work = dir.join("work");
	fs::create_dir_all(&work).unwrap();

	let scan = Scan::of(&work, &listen.dir, clock, &mut Vec::new()).unwrap();
	seed::declare(&scan, &declaration()).unwrap();
	let library = library::of(&scan).unwrap();

	(scan, library)
}
